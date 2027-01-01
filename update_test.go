package main

import (
	"archive/tar"
	"archive/zip"
	"bytes"
	"compress/gzip"
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

func TestFindAssetForPlatform(t *testing.T) {
	release := Release{
		TagName: "v0.73.0",
		Assets: []Asset{
			{Name: "frp_0.73.0_linux_amd64.tar.gz", BrowserDownloadURL: "linux-amd64"},
			{Name: "frp_0.73.0_linux_arm.tar.gz", BrowserDownloadURL: "linux-arm"},
			{Name: "frp_0.73.0_linux_arm_hf.tar.gz", BrowserDownloadURL: "linux-arm-hf"},
			{Name: "frp_0.73.0_linux_arm64.tar.gz", BrowserDownloadURL: "linux-arm64"},
			{Name: "frp_0.73.0_windows_amd64.zip", BrowserDownloadURL: "windows-amd64"},
			{Name: "frp_0.73.0_windows_arm64.zip", BrowserDownloadURL: "windows-arm64"},
			{Name: "frp_sha256_checksums.txt", BrowserDownloadURL: "checksums"},
		},
	}

	cases := []struct {
		goos, goarch string
		want         string
		ok           bool
	}{
		{"windows", "amd64", "windows-amd64", true},
		{"windows", "arm64", "windows-arm64", true},
		{"linux", "amd64", "linux-amd64", true},
		{"linux", "arm64", "linux-arm64", true},
		{"linux", "arm", "linux-arm", true},
		{"linux", "386", "", false},
		{"windows", "386", "", false},
		{"darwin", "arm64", "", false},
	}

	for _, tc := range cases {
		asset, ok := findAssetForPlatform(tc.goos, tc.goarch, release)
		if ok != tc.ok || asset.BrowserDownloadURL != tc.want {
			t.Errorf("%s/%s: got (%q, %v), want (%q, %v)",
				tc.goos, tc.goarch, asset.BrowserDownloadURL, ok, tc.want, tc.ok)
		}
	}
}

func TestExtractFromZip(t *testing.T) {
	var buf bytes.Buffer
	zw := zip.NewWriter(&buf)
	w, err := zw.Create("frp_test/frpc.exe")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := w.Write([]byte("fake-frpc-binary")); err != nil {
		t.Fatal(err)
	}
	if err := zw.Close(); err != nil {
		t.Fatal(err)
	}

	dir := t.TempDir()
	if err := extractFromZip(buf.Bytes(), dir, "0.73.0"); err != nil {
		t.Fatalf("extractFromZip failed: %v", err)
	}
	assertExtracted(t, dir, "0.73.0")
}

func TestExtractFromTarGz(t *testing.T) {
	var buf bytes.Buffer
	gw := gzip.NewWriter(&buf)
	tw := tar.NewWriter(gw)
	content := []byte("fake-frpc-binary")
	hdr := &tar.Header{
		Name:     "frp_test/frpc",
		Mode:     0755,
		Size:     int64(len(content)),
		Typeflag: tar.TypeReg,
	}
	if err := tw.WriteHeader(hdr); err != nil {
		t.Fatal(err)
	}
	if _, err := tw.Write(content); err != nil {
		t.Fatal(err)
	}
	if err := tw.Close(); err != nil {
		t.Fatal(err)
	}
	if err := gw.Close(); err != nil {
		t.Fatal(err)
	}

	dir := t.TempDir()
	if err := extractFromTarGz(buf.Bytes(), dir, "0.73.0"); err != nil {
		t.Fatalf("extractFromTarGz failed: %v", err)
	}
	assertExtracted(t, dir, "0.73.0")
}

func assertExtracted(t *testing.T, dir, version string) {
	t.Helper()

	binaryPath := filepath.Join(dir, frpcBinaryName)
	data, err := os.ReadFile(binaryPath)
	if err != nil {
		t.Fatalf("read extracted binary: %v", err)
	}
	if string(data) != "fake-frpc-binary" {
		t.Fatalf("unexpected binary content: %q", data)
	}
	if runtime.GOOS != "windows" {
		info, err := os.Stat(binaryPath)
		if err != nil {
			t.Fatal(err)
		}
		if info.Mode()&0111 == 0 {
			t.Fatalf("binary is not executable: %v", info.Mode())
		}
	}
	gotVersion, err := os.ReadFile(filepath.Join(dir, "frpc.version"))
	if err != nil {
		t.Fatal(err)
	}
	if string(gotVersion) != version {
		t.Fatalf("version file = %q, want %q", gotVersion, version)
	}
}
