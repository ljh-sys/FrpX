//go:build windows

package main

import (
	"fmt"
	"net/url"
	"os/exec"
	"strings"
	"syscall"
)

const frpcBinaryName = "frpc.exe"

func hideWindow(cmd *exec.Cmd) {
	cmd.SysProcAttr = &syscall.SysProcAttr{HideWindow: true}
}

// configureProcess applies platform specific attributes to a child process.
func configureProcess(cmd *exec.Cmd) {
	hideWindow(cmd)
}

// ensureExecutable makes sure the frpc binary can be executed.
func ensureExecutable(path string) error {
	// Windows uses file extensions instead of executable permission bits.
	return nil
}

// killAllFrpc force-kills all frpc.exe processes on the system.
func killAllFrpc() {
	kill := exec.Command("taskkill", "/F", "/IM", frpcBinaryName)
	hideWindow(kill)
	_ = kill.Run()
}

// enableAutoStart registers FrpX in the current user's Run key.
func enableAutoStart(exePath string) error {
	cmd := exec.Command("reg", "add",
		`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
		"/v", "FrpX",
		"/t", "REG_SZ",
		"/d", fmt.Sprintf(`"%s"`, exePath),
		"/f",
	)
	hideWindow(cmd)
	return cmd.Run()
}

// disableAutoStart removes FrpX from the current user's Run key.
func disableAutoStart() error {
	cmd := exec.Command("reg", "delete",
		`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
		"/v", "FrpX",
		"/f",
	)
	hideWindow(cmd)
	_ = cmd.Run()
	return nil
}

// getOSProxy reads the system proxy from the Windows registry.
func getOSProxy() *url.URL {
	val, err := readRegistryString(`Software\Microsoft\Windows\CurrentVersion\Internet Settings`, "ProxyServer")
	if err != nil || val == "" {
		return nil
	}
	// Could be "http=proxy:8080;https=proxy:8080" or just "proxy:8080"
	val = strings.TrimSpace(val)
	if !strings.Contains(val, "=") {
		if u, err := url.Parse("http://" + val); err == nil {
			return u
		}
		return nil
	}
	for _, part := range strings.Split(val, ";") {
		part = strings.TrimSpace(part)
		if strings.HasPrefix(part, "https=") {
			if u, err := url.Parse("http://" + strings.TrimPrefix(part, "https=")); err == nil {
				return u
			}
		}
	}
	for _, part := range strings.Split(val, ";") {
		part = strings.TrimSpace(part)
		if strings.HasPrefix(part, "http=") {
			if u, err := url.Parse("http://" + strings.TrimPrefix(part, "http=")); err == nil {
				return u
			}
		}
	}
	return nil
}

// readRegistryString reads a string value from the Windows registry.
func readRegistryString(keyPath, valueName string) (string, error) {
	cmd := exec.Command("reg", "query", `HKCU\`+keyPath, "/v", valueName)
	hideWindow(cmd)
	out, err := cmd.CombinedOutput()
	if err != nil {
		return "", err
	}

	for _, line := range strings.Split(string(out), "\n") {
		line = strings.TrimSpace(line)
		if strings.Contains(line, valueName) {
			parts := strings.SplitN(line, "REG_SZ", 2)
			if len(parts) == 2 {
				return strings.TrimSpace(parts[1]), nil
			}
		}
	}
	return "", fmt.Errorf("not found")
}
