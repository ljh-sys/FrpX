//go:build linux

package main

import (
	"context"
	"fmt"
	"net"
	"net/url"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"time"
)

const frpcBinaryName = "frpc"

// configureProcess puts frpc in its own process group so it can be
// terminated cleanly without affecting FrpX.
func configureProcess(cmd *exec.Cmd) {
	cmd.SysProcAttr = &syscall.SysProcAttr{Setpgid: true}
}

// ensureExecutable sets executable permission bits on the frpc binary.
func ensureExecutable(path string) error {
	return os.Chmod(path, 0755)
}

// killAllFrpc terminates all frpc processes owned by the current user.
// It scans /proc directly, so it works without pkill/killall installed.
func killAllFrpc() {
	entries, err := os.ReadDir("/proc")
	if err != nil {
		return
	}

	myUID := uint32(os.Getuid())
	var pids []int

	for _, entry := range entries {
		pid, err := strconv.Atoi(entry.Name())
		if err != nil || pid <= 1 || pid == os.Getpid() {
			continue
		}
		info, err := os.Stat(filepath.Join("/proc", entry.Name()))
		if err != nil {
			continue
		}
		st, ok := info.Sys().(*syscall.Stat_t)
		if !ok || st.Uid != myUID {
			continue
		}
		comm, err := os.ReadFile(filepath.Join("/proc", entry.Name(), "comm"))
		if err != nil {
			continue
		}
		name := strings.TrimSpace(string(comm))
		if name == frpcBinaryName || name == "frpc" {
			pids = append(pids, pid)
		}
	}

	if len(pids) == 0 {
		return
	}

	// Ask processes to exit gracefully first.
	for _, pid := range pids {
		_ = syscall.Kill(pid, syscall.SIGTERM)
	}

	deadline := time.Now().Add(2 * time.Second)
	for time.Now().Before(deadline) {
		alive := false
		for _, pid := range pids {
			if syscall.Kill(pid, 0) == nil {
				alive = true
				break
			}
		}
		if !alive {
			return
		}
		time.Sleep(50 * time.Millisecond)
	}

	// Force kill remaining processes.
	for _, pid := range pids {
		if syscall.Kill(pid, 0) == nil {
			_ = syscall.Kill(pid, syscall.SIGKILL)
		}
	}
}

func autostartFilePath() string {
	configDir, err := os.UserConfigDir()
	if err != nil || configDir == "" {
		home, _ := os.UserHomeDir()
		configDir = filepath.Join(home, ".config")
	}
	return filepath.Join(configDir, "autostart", "frpx.desktop")
}

func quoteDesktopExec(path string) string {
	replacer := strings.NewReplacer(
		`\`, `\\`,
		`"`, `\"`,
		"`", "\\`",
		`$`, `\$`,
		`%`, `%%`,
	)
	return `"` + replacer.Replace(path) + `"`
}

// enableAutoStart creates an XDG autostart desktop entry for the current user.
func enableAutoStart(exePath string) error {
	path := autostartFilePath()
	if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
		return err
	}
	content := fmt.Sprintf(`[Desktop Entry]
Type=Application
Version=1.0
Name=FrpX
Comment=frp lightweight desktop client
Exec=%s
Terminal=false
Categories=Network;Utility;
StartupNotify=false
X-GNOME-Autostart-enabled=true
`, quoteDesktopExec(exePath))
	return os.WriteFile(path, []byte(content), 0644)
}

// disableAutoStart removes the XDG autostart desktop entry.
func disableAutoStart() error {
	err := os.Remove(autostartFilePath())
	if os.IsNotExist(err) {
		return nil
	}
	return err
}

// getOSProxy reads the GNOME desktop proxy settings when available.
func getOSProxy() *url.URL {
	if _, err := exec.LookPath("gsettings"); err != nil {
		return nil
	}
	ctx, cancel := context.WithTimeout(context.Background(), 800*time.Millisecond)
	defer cancel()

	mode := trimGSettings(gsettingsGet(ctx, "org.gnome.system.proxy", "mode"))
	if mode != "manual" {
		return nil
	}

	host := trimGSettings(gsettingsGet(ctx, "org.gnome.system.proxy.https", "host"))
	port := strings.TrimSpace(gsettingsGet(ctx, "org.gnome.system.proxy.https", "port"))
	if host == "" {
		host = trimGSettings(gsettingsGet(ctx, "org.gnome.system.proxy.http", "host"))
		port = strings.TrimSpace(gsettingsGet(ctx, "org.gnome.system.proxy.http", "port"))
	}
	if host == "" {
		return nil
	}
	addr := host
	if port != "" && port != "0" {
		addr = net.JoinHostPort(host, port)
	}
	u, err := url.Parse("http://" + addr)
	if err != nil {
		return nil
	}
	return u
}

func gsettingsGet(ctx context.Context, schema, key string) string {
	out, err := exec.CommandContext(ctx, "gsettings", "get", schema, key).Output()
	if err != nil {
		return ""
	}
	return string(out)
}

func trimGSettings(value string) string {
	return strings.Trim(strings.TrimSpace(value), "'")
}
