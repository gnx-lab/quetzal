#!/usr/bin/env bash
# Run from the extracted Linux x86_64 gnxbox archive, never from a network pipe.
set -euo pipefail

if [[ $EUID != 0 || $(uname -sm) != 'Linux x86_64' || ! -c /dev/kvm ]]; then
  echo 'Run as root on a Linux x86_64 host with /dev/kvm.' >&2
  exit 1
fi

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
# Validate all three payloads before changing the current installation.
"$root/gnxbox" access --version
"$root/gnxbox" fungi --version
"$root/gnxbox" verify-host-bundle "$root/host"

dest=/usr/local/lib/gnxbox
install -d -m 0755 "$dest/libexec" /usr/local/bin
install -m 0755 "$root/gnxbox" "$dest/gnxbox"
install -m 0755 "$root/libexec/quetzal-access" "$root/libexec/fungi" "$dest/libexec/"
install -m 0644 "$root/libexec/SHA256SUMS.txt" "$dest/libexec/"
ln -sfnT "$dest/gnxbox" /usr/local/bin/gnxbox
exec /usr/local/bin/gnxbox init --bundle "$root/host" "$@"
