//go:build darwin

package main

import (
	"bufio"
	"bytes"
	"encoding/xml"
	"fmt"
	"net"
	"net/url"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

const (
	frpcBinaryName    = "frpc"
	launchAgentLabel  = "com.github.ljh-sys.FrpX"
	launchAgentFolder = "Library/LaunchAgents"
)

// configureProcess applies platform specific attributes to a child process.
// macOS does not need extra process flags for the frpc child process.
func configureProcess(cmd *exec.Cmd) {}

// ensureExecutable makes sure the frpc binary can be executed.
func ensureExecutable(path string) error {
	return os.Chmod(path, 0755)
}

// killAllFrpc terminates all running frpc processes owned by the current user.
func killAllFrpc() {
	if _, err := exec.LookPath("pkill"); err != nil {
		return
	}
	_ = exec.Command("pkill", "-x", frpcBinaryName).Run()
}

func launchAgentPath() (string, error) {
	home, err := os.UserHomeDir()
	if err != nil || home == "" {
		return "", fmt.Errorf("cannot resolve user home directory")
	}
	return filepath.Join(home, launchAgentFolder, launchAgentLabel+".plist"), nil
}

func xmlEscape(value string) string {
	var b strings.Builder
	_ = xml.EscapeText(&b, []byte(value))
	return b.String()
}

// enableAutoStart installs a per-user LaunchAgent that starts FrpX at login.
func enableAutoStart(exePath string) error {
	path, err := launchAgentPath()
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
		return err
	}

	content := fmt.Sprintf(`<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>%s</string>
	<key>ProgramArguments</key>
	<array>
		<string>%s</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
`, xmlEscape(launchAgentLabel), xmlEscape(exePath))

	if err := os.WriteFile(path, []byte(content), 0644); err != nil {
		return err
	}

	domain := fmt.Sprintf("gui/%d", os.Getuid())
	_ = exec.Command("launchctl", "bootout", domain, path).Run()
	_ = exec.Command("launchctl", "bootstrap", domain, path).Run()
	return nil
}

// disableAutoStart removes the login LaunchAgent.
func disableAutoStart() error {
	path, err := launchAgentPath()
	if err != nil {
		return err
	}
	domain := fmt.Sprintf("gui/%d", os.Getuid())
	_ = exec.Command("launchctl", "bootout", domain, path).Run()

	err = os.Remove(path)
	if os.IsNotExist(err) {
		return nil
	}
	return err
}

// getOSProxy reads the system HTTP/HTTPS proxy configuration via scutil.
func getOSProxy() *url.URL {
	out, err := exec.Command("scutil", "--proxy").Output()
	if err != nil {
		return nil
	}

	values := map[string]string{}
	scanner := bufio.NewScanner(bytes.NewReader(out))
	for scanner.Scan() {
		parts := strings.SplitN(scanner.Text(), ":", 2)
		if len(parts) != 2 {
			continue
		}
		values[strings.TrimSpace(parts[0])] = strings.TrimSpace(parts[1])
	}

	pick := func(prefix string) *url.URL {
		if values[prefix+"Enable"] != "1" {
			return nil
		}
		host := values[prefix+"Proxy"]
		if host == "" {
			return nil
		}
		addr := host
		if port := values[prefix+"Port"]; port != "" && port != "0" {
			addr = net.JoinHostPort(host, port)
		}
		u, err := url.Parse("http://" + addr)
		if err != nil {
			return nil
		}
		return u
	}

	if u := pick("HTTPS"); u != nil {
		return u
	}
	return pick("HTTP")
}
