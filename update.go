package main

import (
	"archive/tar"
	"archive/zip"
	"bytes"
	"compress/gzip"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/url"
	"os"
	"path"
	"path/filepath"
	"runtime"
	"strings"
	"time"
)

const githubAPI = "https://api.github.com/repos/fatedier/frp/releases"

// Release represents a GitHub release.
type Release struct {
	TagName     string  `json:"tag_name"`
	PublishedAt string  `json:"published_at"`
	Assets      []Asset `json:"assets"`
}

// Asset represents a downloadable file in a release.
type Asset struct {
	Name               string `json:"name"`
	BrowserDownloadURL string `json:"browser_download_url"`
	Size               int64  `json:"size"`
}

// newHTTPClient creates an HTTP client with an optional fixed proxy.
// A nil proxyURL forces a direct connection (environment proxy disabled).
func newHTTPClient(timeout time.Duration, proxyURL *url.URL) *http.Client {
	transport := &http.Transport{
		DialContext: (&net.Dialer{
			Timeout:   10 * time.Second,
			KeepAlive: 10 * time.Second,
		}).DialContext,
		TLSHandshakeTimeout: 10 * time.Second,
	}
	if proxyURL != nil {
		transport.Proxy = http.ProxyURL(proxyURL)
	} else {
		// Explicitly disable environment proxies for the direct candidate.
		transport.Proxy = func(*http.Request) (*url.URL, error) { return nil, nil }
	}
	return &http.Client{
		Timeout:   timeout,
		Transport: transport,
	}
}

// getEnvProxy reads proxy settings from environment variables.
func getEnvProxy() *url.URL {
	for _, key := range []string{
		"HTTPS_PROXY", "https_proxy",
		"HTTP_PROXY", "http_proxy",
		"ALL_PROXY", "all_proxy",
	} {
		if p := strings.TrimSpace(os.Getenv(key)); p != "" {
			if !strings.Contains(p, "://") {
				p = "http://" + p
			}
			if u, err := url.Parse(p); err == nil && u.Host != "" {
				return u
			}
		}
	}
	return nil
}

// resolveClient tries environment proxy, OS proxy and direct connection,
// returning a client with the requested timeout using the first working route.
func resolveClient(timeout time.Duration) (*http.Client, error) {
	var candidates []*url.URL
	seen := map[string]bool{}

	addCandidate := func(u *url.URL) {
		if u == nil {
			return
		}
		key := u.String()
		if seen[key] {
			return
		}
		seen[key] = true
		candidates = append(candidates, u)
	}

	addCandidate(getEnvProxy())
	addCandidate(getOSProxy())
	candidates = append(candidates, nil) // direct connection

	for _, proxyURL := range candidates {
		testClient := newHTTPClient(8*time.Second, proxyURL)
		if testConnection(testClient) {
			return newHTTPClient(timeout, proxyURL), nil
		}
	}

	return nil, fmt.Errorf("网络连接失败，请检查网络或代理设置")
}

// checkNetwork tests connectivity and returns a client for API requests.
func checkNetwork() (*http.Client, error) {
	return resolveClient(30 * time.Second)
}

// testConnection quickly tests if frp releases page is reachable.
func testConnection(client *http.Client) bool {
	resp, err := client.Get("https://github.com/fatedier/frp/releases")
	if err != nil {
		return false
	}
	_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 4096))
	_ = resp.Body.Close()
	return resp.StatusCode == 200
}

// FetchReleases gets recent releases from GitHub.
func FetchReleases() ([]Release, error) {
	// Check network first
	client, err := checkNetwork()
	if err != nil {
		return nil, err
	}

	apiURL := githubAPI + "?per_page=10"
	req, err := http.NewRequest("GET", apiURL, nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("Accept", "application/vnd.github.v3+json")
	req.Header.Set("User-Agent", "FrpX/1.0")

	resp, err := client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("网络连接失败: %w", err)
	}
	defer resp.Body.Close()

	body, err := io.ReadAll(io.LimitReader(resp.Body, 2*1024*1024))
	if err != nil {
		return nil, fmt.Errorf("读取数据失败")
	}

	if resp.StatusCode == 403 || resp.StatusCode == 429 {
		return nil, fmt.Errorf("GitHub API 请求过于频繁，请稍后重试")
	}

	if resp.StatusCode != 200 {
		return nil, fmt.Errorf("GitHub API 返回错误 (%d)", resp.StatusCode)
	}

	var releases []Release
	if err := json.Unmarshal(body, &releases); err != nil {
		return nil, fmt.Errorf("解析版本数据失败")
	}

	return releases, nil
}

// GetLocalVersion reads the locally stored frpc version.
func GetLocalVersion(exeDir string) string {
	data, err := os.ReadFile(filepath.Join(exeDir, "frpc.version"))
	if err != nil {
		return ""
	}
	return strings.TrimSpace(string(data))
}

// SetLocalVersion writes the local frpc version marker.
func SetLocalVersion(exeDir, version string) error {
	return os.WriteFile(filepath.Join(exeDir, "frpc.version"), []byte(version), 0644)
}

// DownloadAndExtract downloads an frp release archive and extracts the frpc
// binary for the current platform (zip on Windows, tar.gz on Linux).
func DownloadAndExtract(downloadURL, version, exeDir string) error {
	// Check network first
	client, err := resolveClient(2 * time.Minute)
	if err != nil {
		return err
	}

	req, err := http.NewRequest("GET", downloadURL, nil)
	if err != nil {
		return fmt.Errorf("download failed: %w", err)
	}
	req.Header.Set("User-Agent", "FrpX/1.0")

	resp, err := client.Do(req)
	if err != nil {
		return fmt.Errorf("download failed: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return fmt.Errorf("download failed: HTTP %d", resp.StatusCode)
	}

	archiveData, err := io.ReadAll(io.LimitReader(resp.Body, 200*1024*1024))
	if err != nil {
		return fmt.Errorf("read archive failed: %w", err)
	}
	if len(archiveData) == 0 {
		return fmt.Errorf("download failed: empty response")
	}

	lowerURL := strings.ToLower(downloadURL)
	switch {
	case strings.HasSuffix(lowerURL, ".zip"):
		return extractFromZip(archiveData, exeDir, version)
	case strings.HasSuffix(lowerURL, ".tar.gz"), strings.HasSuffix(lowerURL, ".tgz"):
		return extractFromTarGz(archiveData, exeDir, version)
	case len(archiveData) >= 4 && archiveData[0] == 'P' && archiveData[1] == 'K':
		return extractFromZip(archiveData, exeDir, version)
	case len(archiveData) >= 2 && archiveData[0] == 0x1f && archiveData[1] == 0x8b:
		return extractFromTarGz(archiveData, exeDir, version)
	default:
		return fmt.Errorf("unsupported archive format")
	}
}

func isFrpcBinaryName(name string) bool {
	base := path.Base(name)
	return base == "frpc" || base == "frpc.exe"
}

func extractFromZip(data []byte, exeDir, version string) error {
	zipReader, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		return fmt.Errorf("zip open failed: %w", err)
	}

	// Find frpc binary in the zip
	for _, f := range zipReader.File {
		if f.FileInfo().IsDir() || !isFrpcBinaryName(f.Name) {
			continue
		}
		rc, err := f.Open()
		if err != nil {
			return err
		}
		err = writeFrpcBinary(rc, exeDir, version)
		_ = rc.Close()
		return err
	}

	return fmt.Errorf("frpc binary not found in release archive")
}

func extractFromTarGz(data []byte, exeDir, version string) error {
	gzReader, err := gzip.NewReader(bytes.NewReader(data))
	if err != nil {
		return fmt.Errorf("gzip open failed: %w", err)
	}
	defer gzReader.Close()

	tarReader := tar.NewReader(gzReader)
	for {
		header, err := tarReader.Next()
		if err == io.EOF {
			break
		}
		if err != nil {
			return fmt.Errorf("tar read failed: %w", err)
		}
		if header.Typeflag != tar.TypeReg && header.Typeflag != tar.TypeRegA {
			continue
		}
		if !isFrpcBinaryName(header.Name) {
			continue
		}
		return writeFrpcBinary(tarReader, exeDir, version)
	}

	return fmt.Errorf("frpc binary not found in release archive")
}

func writeFrpcBinary(r io.Reader, exeDir, version string) error {
	if err := os.MkdirAll(exeDir, 0755); err != nil {
		return err
	}

	destPath := filepath.Join(exeDir, frpcBinaryName)
	tmpPath := destPath + ".tmp"

	// Always clean up .tmp file when done
	defer os.Remove(tmpPath)

	out, err := os.OpenFile(tmpPath, os.O_CREATE|os.O_WRONLY|os.O_TRUNC, 0755)
	if err != nil {
		return err
	}
	if _, err := io.Copy(out, r); err != nil {
		_ = out.Close()
		return err
	}
	if err := out.Close(); err != nil {
		return err
	}
	if err := ensureExecutable(tmpPath); err != nil {
		return err
	}

	// Replace old frpc binary
	if err := os.Remove(destPath); err != nil && !os.IsNotExist(err) {
		return err
	}
	if err := os.Rename(tmpPath, destPath); err != nil {
		return err
	}

	// Write version marker
	return SetLocalVersion(exeDir, version)
}

// platformArchCandidates lists frp release architecture names for an arch.
func platformArchCandidates(goarch string) []string {
	switch goarch {
	case "amd64":
		return []string{"amd64"}
	case "arm64":
		return []string{"arm64"}
	case "arm":
		return []string{"arm", "arm_hf"}
	case "386":
		return []string{"386"}
	case "riscv64":
		return []string{"riscv64"}
	case "loong64":
		return []string{"loong64"}
	case "mips64":
		return []string{"mips64"}
	case "mips64le":
		return []string{"mips64le"}
	case "mips":
		return []string{"mips"}
	case "mipsle":
		return []string{"mipsle"}
	default:
		return []string{goarch}
	}
}

func findAssetForPlatform(osName, goarch string, release Release) (Asset, bool) {
	archiveExt := ".tar.gz"
	if osName == "windows" {
		archiveExt = ".zip"
	}

	for _, arch := range platformArchCandidates(goarch) {
		marker := "_" + osName + "_" + arch + "."
		for _, a := range release.Assets {
			name := strings.ToLower(a.Name)
			if strings.Contains(name, marker) && strings.HasSuffix(name, archiveExt) {
				return a, true
			}
		}
	}
	return Asset{}, false
}

// FindPlatformAsset finds the frp release asset matching the current OS/arch.
func FindPlatformAsset(release Release) (Asset, bool) {
	return findAssetForPlatform(runtime.GOOS, runtime.GOARCH, release)
}

// CurrentPlatform returns a string like "windows_amd64".
func CurrentPlatform() string {
	return runtime.GOOS + "_" + runtime.GOARCH
}
