#!/usr/bin/env node
// Sync the release version into package.json, Cargo.toml and tauri.conf.json.
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error("Usage: node scripts/set-version.mjs <x.y.z[-prerelease]>");
  process.exit(1);
}
const numeric = version.split(/[-+]/)[0];

const pkg = JSON.parse(readFileSync("package.json", "utf8"));
pkg.version = numeric;
writeFileSync("package.json", JSON.stringify(pkg, null, 2) + "\n");

const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
conf.version = numeric;
writeFileSync("src-tauri/tauri.conf.json", JSON.stringify(conf, null, 2) + "\n");

let cargo = readFileSync("src-tauri/Cargo.toml", "utf8");
cargo = cargo.replace(/^version = ".*"$/m, `version = "${numeric}"`);
writeFileSync("src-tauri/Cargo.toml", cargo);

// Keep the Linux RPM `Provides: frpx = <version>` alias in sync.
const confPath = "src-tauri/tauri.conf.json";
const conf2 = JSON.parse(readFileSync(confPath, "utf8"));
const rpm = conf2?.bundle?.linux?.rpm;
if (rpm?.provides) {
  rpm.provides = rpm.provides.map((p) =>
    p.startsWith("frpx") ? `frpx = ${numeric}` : p,
  );
  writeFileSync(confPath, JSON.stringify(conf2, null, 2) + "\n");
}

console.log(`Version set to ${numeric}`);
