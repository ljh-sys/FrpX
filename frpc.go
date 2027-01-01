package main

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

// Frpc manages the frpc child process.
type Frpc struct {
	mu       sync.Mutex
	cmd      *exec.Cmd
	done     chan struct{}
	dataDir  string
	running  bool
	logs     []logEntry
	logMu    sync.RWMutex
	logIndex int64 // monotonically increasing
}

type logEntry struct {
	Index int64  `json:"index"`
	Time  string `json:"time"`
	Level string `json:"level"`
	Text  string `json:"text"`
}

var (
	logBufSize = 500
	logTimeFmt = "15:04:05"
)

func NewFrpc(dataDir string) *Frpc {
	return &Frpc{dataDir: dataDir}
}

// Start kills all existing frpc processes, then launches a fresh one.
func (f *Frpc) Start() error {
	f.mu.Lock()
	defer f.mu.Unlock()

	// Kill all frpc processes first
	killAllFrpc()
	f.running = false
	f.cmd = nil
	f.done = nil

	frpcPath := filepath.Join(f.dataDir, frpcBinaryName)
	cfgPath := filepath.Join(f.dataDir, "frpc.toml")

	info, err := os.Stat(frpcPath)
	if err != nil || info.IsDir() {
		return fmt.Errorf("%s not found", frpcBinaryName)
	}
	if err := ensureExecutable(frpcPath); err != nil {
		return fmt.Errorf("failed to make %s executable: %w", frpcBinaryName, err)
	}

	cmd := exec.Command(frpcPath, "-c", cfgPath)
	cmd.Dir = f.dataDir
	configureProcess(cmd)

	stdoutR, stdoutW, err := os.Pipe()
	if err != nil {
		return fmt.Errorf("failed to create stdout pipe: %w", err)
	}
	stderrR, stderrW, err := os.Pipe()
	if err != nil {
		_ = stdoutR.Close()
		_ = stdoutW.Close()
		return fmt.Errorf("failed to create stderr pipe: %w", err)
	}

	cmd.Stdout = stdoutW
	cmd.Stderr = stderrW

	if err := cmd.Start(); err != nil {
		_ = stdoutR.Close()
		_ = stdoutW.Close()
		_ = stderrR.Close()
		_ = stderrW.Close()
		return fmt.Errorf("failed to start frpc: %w", err)
	}

	// Close parent copies of the write ends so readers see EOF on exit.
	_ = stdoutW.Close()
	_ = stderrW.Close()

	done := make(chan struct{})
	f.cmd = cmd
	f.done = done
	f.running = true

	var logWg sync.WaitGroup
	logWg.Add(2)
	go func() {
		defer logWg.Done()
		defer stdoutR.Close()
		f.readLog(stdoutR)
	}()
	go func() {
		defer logWg.Done()
		defer stderrR.Close()
		f.readLog(stderrR)
	}()

	go func() {
		_ = cmd.Wait()
		logWg.Wait()

		f.mu.Lock()
		if f.cmd == cmd {
			f.running = false
			f.cmd = nil
			f.done = nil
		}
		f.mu.Unlock()
		close(done)
	}()

	return nil
}

func (f *Frpc) readLog(r io.Reader) {
	scanner := bufio.NewScanner(r)
	scanner.Buffer(make([]byte, 64*1024), 1024*1024)
	for scanner.Scan() {
		line := strings.TrimSpace(stripANSI(scanner.Text()))
		if line != "" {
			f.addLog(line)
		}
	}
}

func stripANSI(s string) string {
	var result []byte
	inEscape := false
	for i := 0; i < len(s); i++ {
		if s[i] == '\x1b' {
			inEscape = true
			continue
		}
		if inEscape {
			if (s[i] >= 'a' && s[i] <= 'z') || (s[i] >= 'A' && s[i] <= 'Z') {
				inEscape = false
			}
			continue
		}
		result = append(result, s[i])
	}
	return string(result)
}

func (f *Frpc) addLog(text string) {
	f.logMu.Lock()
	defer f.logMu.Unlock()

	f.logIndex++
	f.logs = append(f.logs, logEntry{
		Index: f.logIndex,
		Time:  time.Now().Format(logTimeFmt),
		Level: detectLevel(text),
		Text:  text,
	})

	// Trim old logs
	if len(f.logs) > logBufSize {
		f.logs = f.logs[len(f.logs)-logBufSize:]
	}
}

// GetLogs returns recent log lines.
func (f *Frpc) GetLogs() []logEntry {
	f.logMu.RLock()
	defer f.logMu.RUnlock()
	result := make([]logEntry, len(f.logs))
	copy(result, f.logs)
	return result
}

// GetLogsSince returns log entries with index > since.
func (f *Frpc) GetLogsSince(since int64) []logEntry {
	f.logMu.RLock()
	defer f.logMu.RUnlock()
	var result []logEntry
	for _, e := range f.logs {
		if e.Index > since {
			result = append(result, e)
		}
	}
	return result
}

// ClearLogs clears the log buffer and resets the index counter.
func (f *Frpc) ClearLogs() {
	f.logMu.Lock()
	defer f.logMu.Unlock()
	f.logs = nil
	f.logIndex = 0
}

// detectLevel extracts log level from frpc log output.
// frpc uses [I]/[W]/[E]/[D] markers and log-level keywords.
func detectLevel(text string) string {
	upper := text
	if len(upper) > 50 {
		upper = upper[:50]
	}
	upper = strings.ToUpper(upper)
	if strings.Contains(upper, "[E]") || strings.Contains(upper, "ERROR") || strings.Contains(upper, "FATAL") {
		return "error"
	}
	if strings.Contains(upper, "[W]") || strings.Contains(upper, "WARN") {
		return "warn"
	}
	if strings.Contains(upper, "[I]") || strings.Contains(upper, "INFO") {
		return "info"
	}
	if strings.Contains(upper, "[D]") || strings.Contains(upper, "DEBUG") {
		return "debug"
	}
	return ""
}

// Stop force-kills all frpc processes and waits for cleanup.
func (f *Frpc) Stop() error {
	f.mu.Lock()
	cmd := f.cmd
	done := f.done
	f.mu.Unlock()

	// Kill all frpc processes (including stale ones from previous runs)
	killAllFrpc()

	// Wait for our managed process to exit and readers to drain.
	if cmd != nil && done != nil {
		select {
		case <-done:
		case <-time.After(3 * time.Second):
			if cmd.Process != nil {
				_ = cmd.Process.Kill()
			}
			select {
			case <-done:
			case <-time.After(time.Second):
			}
		}
	}

	f.mu.Lock()
	if f.cmd == cmd {
		f.running = false
		f.cmd = nil
		f.done = nil
	}
	f.mu.Unlock()
	return nil
}

func (f *Frpc) Running() bool {
	f.mu.Lock()
	defer f.mu.Unlock()
	return f.running
}
