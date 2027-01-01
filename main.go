package main

import (
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"sync"

	"github.com/wailsapp/wails/v2"
	"github.com/wailsapp/wails/v2/pkg/options"
	"github.com/wailsapp/wails/v2/pkg/options/assetserver"
	"github.com/wailsapp/wails/v2/pkg/options/linux"
	"github.com/wailsapp/wails/v2/pkg/options/windows"
)

//go:embed frontend/*
var frontendFiles embed.FS
var frontendFS fs.FS

//go:embed assets/icon.png
var linuxIcon []byte

func init() {
	var err error
	frontendFS, err = fs.Sub(frontendFiles, "frontend")
	if err != nil {
		panic(err)
	}
}

// ── Settings ──

type Settings struct {
	CloseBehavior string `json:"close_behavior"`
	Autostart     bool   `json:"autostart"`
	AutoStartFrpc bool   `json:"auto_start_frpc"`
}

var (
	settings   Settings
	settingsMu sync.RWMutex

	dataDirOnce     sync.Once
	resolvedDataDir string
)

const settingsFile = "frpx_settings.json"
const defaultConfig = `serverAddr = "127.0.0.1"
serverPort = 7200

auth.method = "token"
auth.token = ""

[[proxies]]
name = "my_service"
type = "tcp"
localIp = "127.0.0.1"
localPort = 25565
remotePort = 1000
`

// getDataDir returns the directory used for frpc, config and settings.
// It prefers a portable "data" folder next to the executable. If that
// location is not writable (for example when installed to /usr/bin or
// Program Files), it falls back to the per-user config directory.
func getDataDir() string {
	dataDirOnce.Do(func() {
		resolvedDataDir = resolveDataDir()
	})
	return resolvedDataDir
}

func resolveDataDir() string {
	if dir := strings.TrimSpace(os.Getenv("FRPX_DATA_DIR")); dir != "" {
		if err := os.MkdirAll(dir, 0755); err == nil {
			return dir
		}
	}

	if exePath, err := os.Executable(); err == nil {
		if resolved, err := filepath.EvalSymlinks(exePath); err == nil {
			exePath = resolved
		}
		exeDir := filepath.Dir(exePath)
		// Installers place an "installed.flag" marker next to the executable, and
		// AppImage runtimes expose APPIMAGE/APPDIR. In those cases always store
		// user data in the per-user config directory instead of next to the
		// executable (which may still be writable, e.g. with extract-and-run).
		_, markerErr := os.Stat(filepath.Join(exeDir, "installed.flag"))
		isAppImage := os.Getenv("APPIMAGE") != "" || os.Getenv("APPDIR") != ""
		isAppBundle := strings.HasSuffix(filepath.ToSlash(exeDir), ".app/Contents/MacOS")
		if os.IsNotExist(markerErr) && !isAppImage && !isAppBundle {
			portableDir := filepath.Join(exeDir, "data")
			if err := os.MkdirAll(portableDir, 0755); err == nil && isDirWritable(portableDir) {
				return portableDir
			}
		}
	}

	base, err := os.UserConfigDir()
	if err != nil || base == "" {
		if home, homeErr := os.UserHomeDir(); homeErr == nil {
			base = filepath.Join(home, ".config")
		} else {
			base = "."
		}
	}
	fallbackDir := filepath.Join(base, "FrpX")
	if err := os.MkdirAll(fallbackDir, 0755); err != nil {
		// Last resort: current working directory.
		fallbackDir = filepath.Join(".", "data")
		_ = os.MkdirAll(fallbackDir, 0755)
	}
	return fallbackDir
}

func isDirWritable(dir string) bool {
	f, err := os.CreateTemp(dir, ".frpx-write-test-*")
	if err != nil {
		return false
	}
	name := f.Name()
	_ = f.Close()
	_ = os.Remove(name)
	return true
}

func loadSettings(dataDir string) {
	settingsMu.Lock()
	defer settingsMu.Unlock()

	settings = Settings{
		CloseBehavior: "exit",
	}

	data, err := os.ReadFile(filepath.Join(dataDir, settingsFile))
	if err != nil {
		return
	}
	_ = json.Unmarshal(data, &settings)
	if settings.CloseBehavior == "" {
		settings.CloseBehavior = "exit"
	}
}

func saveSettingsFile(dataDir string) error {
	settingsMu.RLock()
	snapshot := settings
	settingsMu.RUnlock()

	if err := os.MkdirAll(dataDir, 0755); err != nil {
		return err
	}
	data, err := json.MarshalIndent(snapshot, "", "  ")
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(dataDir, settingsFile), data, 0644)
}

// ── Main ──

func main() {
	app := NewApp()

	err := wails.Run(&options.App{
		Title:     "FrpX",
		Width:     720,
		Height:    580,
		MinWidth:  720,
		MinHeight: 580,
		AssetServer: &assetserver.Options{
			Assets: frontendFS,
		},
		OnStartup:  app.startup,
		OnShutdown: app.shutdown,
		Bind: []interface{}{
			app,
		},
		Windows: &windows.Options{
			WebviewIsTransparent: false,
			WindowIsTranslucent:  false,
		},
		Linux: &linux.Options{
			ProgramName:      "frpx",
			Icon:             linuxIcon,
			WebviewGpuPolicy: linux.WebviewGpuPolicyNever,
		},
	})

	if err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}
}

// ── Helpers ──

func extractTOMLValue(content, key string) string {
	for _, line := range strings.Split(content, "\n") {
		line = strings.TrimSpace(line)
		if strings.HasPrefix(line, key) && strings.Contains(line, "=") {
			parts := strings.SplitN(line, "=", 2)
			if len(parts) == 2 {
				val := strings.TrimSpace(parts[1])
				val = strings.Trim(val, `"`)
				return val
			}
		}
	}
	return ""
}

func stripV(tag string) string {
	return strings.TrimPrefix(tag, "v")
}
