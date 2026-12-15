#!/usr/bin/env bash
# Online build step only. The packager consumes the resulting directory offline.
set -euo pipefail
umask 022

if [[ $# -lt 1 || $# -gt 2 || -z $1 ]]; then
  echo "usage: sudo bash scripts/prepare-host.sh DIR [chrome|chromium]" >&2
  exit 2
fi
template=${2-chromium}
case "$template" in
  chrome|chromium) ;;
  *)
    echo "Unknown host template: $template (expected chrome or chromium)." >&2
    exit 2
    ;;
esac
if [[ $EUID != 0 || $(uname -sm) != 'Linux x86_64' ]]; then
  echo 'Host preparation requires root on Linux x86_64.' >&2
  exit 1
fi

repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
mkdir -p -- "$1"
cd -- "$1"
if [[ -n $(find . -mindepth 1 -print -quit) ]]; then
  echo "Refusing to overwrite a nonempty host directory: $PWD" >&2
  exit 1
fi

# Verify the upstream archive (not just the extracted binary) and AWS CI kernel.
archive=firecracker-v1.11.0-x86_64.tgz
work=$(mktemp -d "$PWD/.download.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
(
  cd -- "$work"
  curl -qfsSL --proto '=https' -o "$archive" \
    "https://github.com/firecracker-microvm/firecracker/releases/download/v1.11.0/$archive"
  curl -qfsSL --proto '=https' -o vmlinux \
    https://s3.amazonaws.com/spec.ccfc.min/firecracker-ci/v1.11/x86_64/vmlinux-6.1.102
  sha256sum --check --strict <<'SUMS'
38ad6fb34273b2fa616956237b15ea6e064cf21336b0d990d5de347b35b9328b  firecracker-v1.11.0-x86_64.tgz
cf42303c29e8c4a02798f357ba056c5567baf074aaed4eec78c997fb9df08cf9  vmlinux
SUMS
  tar -xOzf "$archive" release-v1.11.0-x86_64/firecracker-v1.11.0-x86_64 > firecracker
  chmod 0755 firecracker
)

GNXBOX_DIR="$PWD" GNXBOX_IMAGE_SIZE=4G bash "$repo/apps/runtime/templates/$template/build.sh"
mv "$work/firecracker" "$work/vmlinux" .
sha256sum firecracker vmlinux "templates/$template/rootfs.ext4" "templates/$template/template.json" > "$work/SHA256SUMS.txt"
mv "$work/SHA256SUMS.txt" .
