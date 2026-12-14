#!/usr/bin/env bash
# One-command host setup for Gnxbox on Ubuntu/Debian/Proxmox (Linux x86_64 with /dev/kvm).
set -euo pipefail

if [ "$(id -u)" -ne 0 ]; then
  echo "Run as root: sudo ./scripts/setup.sh" >&2
  exit 1
fi

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BASE_DIR="${GNXBOX_DIR:-/opt/firecracker-browser}"

echo "==> 1/4 Installing minimal host prerequisites (nftables, iproute2, e2fsprogs, curl)..."
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq nftables iproute2 e2fsprogs curl ca-certificates openssl

echo "==> 2/4 Installing gnxbox binary..."
if [ -x "${REPO_DIR}/target/release/gnxbox" ]; then
  install -m 0755 "${REPO_DIR}/target/release/gnxbox" /usr/local/bin/gnxbox
elif [ -x /usr/local/bin/gnxbox ]; then
  echo "Using existing /usr/local/bin/gnxbox"
elif command -v cargo >/dev/null 2>&1; then
  (cd "$REPO_DIR" && cargo build --release)
  install -m 0755 "${REPO_DIR}/target/release/gnxbox" /usr/local/bin/gnxbox
else
  echo "No prebuilt gnxbox binary and cargo not found. Run scripts/install.sh or build first." >&2
  exit 1
fi

echo "==> 3/4 Building default 'chrome' Firecracker template (TZ=${GNXBOX_GUEST_TZ:-UTC}, LANG=${GNXBOX_GUEST_LOCALE:-en_US.UTF-8})..."
chmod +x "${REPO_DIR}/templates/chrome/build.sh"
GNXBOX_DIR="$BASE_DIR" "${REPO_DIR}/templates/chrome/build.sh"

echo "==> 4/4 Writing /etc/gnxbox.env and systemd units..."
if [ ! -f /etc/gnxbox.env ]; then
  HOST_IP=$(hostname -I | awk '{print $1}')
  TOK=$(openssl rand -hex 24)
  cat > /etc/gnxbox.env <<EOF
GNXBOX_DIR=${BASE_DIR}
GNXBOX_HOST_LAN_IP=${HOST_IP}
GNXBOX_LAN_CIDR=192.168.0.0/16
GNXBOX_PROXY_HOST_IP=${HOST_IP}
GNXBOX_ALLOWED_CLIENT_IPS=${HOST_IP}
GNXBOX_LAN_IF=$(ip route show default | awk '/default/ {print $5; exit}')
GNXBOX_BUILTIN_PROXY=true
GNXBOX_API_PORT=18085
GNXBOX_IDLE_FREEZE_MIN=15
GNXBOX_API_TOKEN=${TOK}
EOF
  chmod 600 /etc/gnxbox.env
  echo "Generated /etc/gnxbox.env (chmod 600)."
fi

install -m 0644 "${REPO_DIR}/deploy/gnxbox@.service" /etc/systemd/system/gnxbox@.service
install -m 0644 "${REPO_DIR}/deploy/gnxbox-api.service" /etc/systemd/system/gnxbox-api.service
systemctl daemon-reload

echo ""
echo "==> Running gnxbox doctor:"
set -a && source /etc/gnxbox.env && set +a
/usr/local/bin/gnxbox doctor
echo ""
echo "Ready! Start the control API with: sudo systemctl enable --now gnxbox-api.service"
echo "Create your first session with:    sudo gnxbox create default --template chrome && sudo gnxbox start default"
