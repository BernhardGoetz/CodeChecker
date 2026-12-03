#!/usr/bin/env bash
# Holt den offiziellen Podman-Installer für Windows (MSI, Version und
# SHA-256 fest gepinnt), prüft die Prüfsumme und legt ihn samt Lizenz in den
# Ressourcenordner, den Windows-Release-Builds mitliefern
# (src-tauri/tauri.release.windows.conf.json -> podman/).
#
#   scripts/fetch-podman-installer.sh [Zielordner]
#
# Podman >= 6.2: Nur Maschinen, die Podman ab 6.2 anlegt, bekommen unter
# WSL >= 2.9/3.x die cgroup-Controller (memory, pids, cpu), die die Sandbox
# braucht (Release-Notes 6.2.0: natives systemd in der WSL-Maschine; Podman
# #29966/#29749). Podman 6 setzt Windows 11 voraus (6.0 hat Windows 10
# gestrichen) und WSL >= 2.5.1. Der Installer wird von der App
# bzw. dem NSIS-Installer still für den aktuellen Benutzer installiert
# (msiexec /quiet MSIINSTALLPERUSER=1 MACHINE_PROVIDER=wsl, dokumentiert in
# Podmans build_windows.md, Tag v6.2.1, Abschnitt „Test the Windows installer“).
# Der Zielordner (Standard: src-tauri/resources/podman) wird geleert.
set -euo pipefail

# Muss zu PODMAN_VERSION und MSI_SHA256 in src-tauri/src/podman_setup.rs
# passen (Unit-Test).
version="6.2.1"
asset="podman-installer-windows-amd64.msi"
sha256="f53a29fccb6ff1ae999c293c20f340bdc13f7dfb1e6359fe7e67e7d2da5fa23c"
# containers/podman leitet seit 2026 auf podman-container-tools/podman um.
base="https://github.com/podman-container-tools/podman/releases/download/v${version}"
license_url="https://raw.githubusercontent.com/podman-container-tools/podman/v${version}/LICENSE"

root="$(cd "$(dirname "$0")/.." && pwd)"
out="${1:-$root/src-tauri/resources/podman}"

sha256_of() {
  if command -v sha256sum >/dev/null; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "Lade $asset (Podman $version) …"
curl -fsSL --proto '=https' --tlsv1.2 --retry 3 -o "$work/$asset" "$base/$asset"
actual="$(sha256_of "$work/$asset")"
if [ "$actual" != "$sha256" ]; then
  echo "SHA-256 stimmt nicht: erwartet $sha256, erhalten $actual" >&2
  exit 1
fi
curl -fsSL --proto '=https' --tlsv1.2 --retry 3 -o "$work/LICENSE" "$license_url"
grep -q "Apache License" "$work/LICENSE" || {
  echo "Lizenzdatei von Podman unerwartet." >&2
  exit 1
}

rm -rf "$out"
mkdir -p "$out"
cp "$work/$asset" "$out/"
cp "$work/LICENSE" "$out/LICENSE-podman"
printf '%s %s %s\n' "$version" "$asset" "$sha256" >"$out/VERSION.txt"

echo "Podman-Installer ${version} -> $out"
ls -l "$out"
