#!/usr/bin/env bash
# Build a Debian 13 Chromium guest on a connected Linux x86_64 preparation host.
set -euo pipefail
umask 022
if [[ $EUID != 0 || $(uname -sm) != 'Linux x86_64' ]]; then
  echo 'Building the Chromium guest requires root on Linux x86_64.' >&2; exit 1
fi
for cmd in debootstrap wget gpgv curl xz sha256sum unshare chroot mkfs.ext4 e2fsck; do
  command -v "$cmd" >/dev/null || { echo "Missing build dependency: $cmd" >&2; exit 1; }
done
keyring=${GNXBOX_DEBIAN_KEYRING:-/usr/share/keyrings/debian-archive-keyring.gpg}
keyring=$(realpath -m -- "$keyring")
[[ -s "$keyring" ]] || { echo 'Install debian-archive-keyring on the build host.' >&2; exit 1; }
SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
BASE_DIR="${GNXBOX_DIR:-${FC_BROWSER_DIR:-/opt/firecracker-browser}}"
TMPL_DIR="$BASE_DIR/templates/chromium"
IMAGE_SIZE="${GNXBOX_IMAGE_SIZE:-4G}"
TZ_NAME="${GNXBOX_GUEST_TZ:-UTC}"
LOCALE_NAME="${GNXBOX_GUEST_LOCALE:-en_US.UTF-8}"
[[ "$LOCALE_NAME" =~ ^[a-zA-Z0-9_]+\.UTF-8$ ]] || { echo 'Expected a UTF-8 locale, e.g. en_US.UTF-8.' >&2; exit 1; }
[[ "$TZ_NAME" =~ ^[A-Za-z0-9_+/-]+$ && "$TZ_NAME" != /* && "$TZ_NAME" != *..* ]] || { echo 'Invalid timezone.' >&2; exit 1; }
mkdir -p -- "$TMPL_DIR"
cd -- "$TMPL_DIR"
[[ ! -e rootfs.ext4 && ! -L rootfs.ext4 && ! -e template.json && ! -L template.json ]] || { echo 'Use a fresh template directory; refusing to overwrite.' >&2; exit 1; }
work=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
cd -- "$work"
node=node-v22.24.0-linux-x64.tar.xz
curl -qfsSL --proto '=https' -o "$node" "https://nodejs.org/dist/v22.24.0/$node"
sha256sum --check --strict <<'SUMS'
d97f6cf3dcda8aac8401ffc168b0e6b6debb387a10816752e40e4bc88de33fa2  node-v22.24.0-linux-x64.tar.xz
SUMS
root="$work/root"
mkdir "$root"
# Verify Debian metadata before unpacking any packages. The first stage only
# downloads and extracts; package scripts run with private PID, UTS and mounts
# and a minimal /dev. Online package versions are recorded, not pinned.
env -i PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin HOME=/root \
  DEBIAN_FRONTEND=noninteractive unshare --mount --pid --fork --uts --kill-child \
  /bin/bash -euo pipefail -s -- "$root" "$TZ_NAME" "$LOCALE_NAME" "$keyring" "$node" \
  "$(command -v debootstrap)" "${DEBOOTSTRAP_DIR:-/usr/share/debootstrap}" <<'BUILD'
root=$1
timezone=$2
locale=$3
DEBOOTSTRAP_DIR="$7" "$6" --arch=amd64 --variant=minbase --foreign --force-check-gpg \
  --keyring="$4" --include=ca-certificates,debian-archive-keyring \
  trixie "$root" https://deb.debian.org/debian

hostname gnxbox-build
mount -t tmpfs tmpfs "$root/dev"
for device in null zero full random urandom tty; do
  touch "$root/dev/$device"
  mount --bind "/dev/$device" "$root/dev/$device"
done
mkdir "$root/dev/pts" "$root/dev/shm"
ln -s pts/ptmx "$root/dev/ptmx"
ln -s /proc/self/fd "$root/dev/fd"
printf '#!/bin/sh\nexit 101\n' > "$root/usr/sbin/policy-rc.d"
chmod 0755 "$root/usr/sbin/policy-rc.d"
chroot "$root" /debootstrap/debootstrap --second-stage
# Debootstrap mounts and unmounts its own /proc for stage two. Chromium's
# launcher also needs /proc/cpuinfo during the later package-install phase.
mount -t proc proc "$root/proc"
mount -t devpts -o newinstance,ptmxmode=0666,mode=0620,gid=5 devpts "$root/dev/pts"
install -d -m 0755 "$root/usr/local"
tar --no-same-owner -xJf "$5" -C "$root/usr/local" --strip-components=1

# Use only signed Debian main, updates and security repositories.
rm -f "$root/etc/apt/sources.list" "$root/etc/apt/sources.list.d/debian.sources"
cat > "$root/etc/apt/sources.list" <<'APT'
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://deb.debian.org/debian trixie main
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://deb.debian.org/debian trixie-updates main
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://deb.debian.org/debian-security trixie-security main
APT
# Replacing the resolver (rather than following its symlink) keeps host data
# out of the image; the chroot truncates this build-only file before packing.
rm -f "$root/etc/resolv.conf"
awk '$1 == "nameserver" { print $1, $2 }' /etc/resolv.conf > "$root/etc/resolv.conf"
exec chroot "$root" /bin/bash -euo pipefail -s -- "$timezone" "$locale" <<'CHROOT'
apt-get update -qq --error-on=any
apt-get install -y -qq --no-install-recommends \
  ca-certificates curl openssl iproute2 iputils-ping locales tzdata procps \
  util-linux mount passwd dbus-x11 xvfb openbox x11vnc novnc websockify xauth xdotool \
  fonts-liberation fonts-noto-core fonts-noto-color-emoji fonts-dejavu-core \
  chromium chromium-sandbox
[[ -f "/usr/share/zoneinfo/$1" ]]
ln -fs "/usr/share/zoneinfo/$1" /etc/localtime
printf '%s\n' "$1" > /etc/timezone
dpkg-reconfigure -f noninteractive tzdata
printf 'en_US.UTF-8 UTF-8\n%s UTF-8\n' "$2" | sort -u > /etc/locale.gen
locale-gen
# Keep the same guest MCP contract and avoid a second browser download.
mkdir -p /opt/playwright-mcp
cd /opt/playwright-mcp
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm install --ignore-scripts --no-audit --no-fund @playwright/mcp@0.0.87
./node_modules/.bin/playwright-mcp --help >/dev/null
/usr/bin/chromium --version
# Fail rather than silently launch with a disabled browser sandbox.
sandbox=/usr/lib/chromium/chrome-sandbox
[[ -u "$sandbox" && -O "$sandbox" && -x "$sandbox" ]]
useradd -m -s /bin/bash browser
install -d -o browser -g browser -m 0700 /home/browser/chromium-profile /home/browser/.vnc
install -d -m 0755 /usr/share/gnxbox
dpkg-query -W -f='${Package}\t${Version}\n' > /usr/share/gnxbox/debian-packages.tsv
/usr/bin/chromium --version > /usr/share/gnxbox/browser-version.txt
apt-get clean
rm -f /usr/sbin/policy-rc.d /var/lib/dbus/machine-id /etc/machine-id
rm -rf /var/lib/apt/lists/* /root/.npm /tmp/* /var/tmp/*
find /var/log -type f -delete
: > /etc/resolv.conf
CHROOT
BUILD
printf '#!/bin/bash\nexport TZ=%q LANG=%q\n' "$TZ_NAME" "$LOCALE_NAME" > "$root/sbin/fc-init"
cat >> "$root/sbin/fc-init" <<'INIT'
set -eu
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev 2>/dev/null || true
mkdir -p /dev/pts /dev/shm /run /tmp
mount -t devpts devpts /dev/pts
mount -t tmpfs -o size=512M tmpfs /dev/shm
chmod 1777 /tmp /dev/shm
install -d -m 1777 /tmp/.X11-unix
dbus-uuidgen --ensure=/etc/machine-id
FC_IP="172.16.10.2/30"
FC_GW="172.16.10.1"
FC_PROXY="http://172.16.10.1:8899"
FC_SESSION="default"
FC_STARTURL="https://example.gnx"
read -ra args < /proc/cmdline
for tok in "${args[@]}"; do
  case "$tok" in
    fc.ip=*)       FC_IP="${tok#fc.ip=}" ;;
    fc.gw=*)       FC_GW="${tok#fc.gw=}" ;;
    fc.proxy=*)    FC_PROXY="${tok#fc.proxy=}" ;;
    fc.session=*)  FC_SESSION="${tok#fc.session=}" ;;
    fc.starturl=*) FC_STARTURL="${tok#fc.starturl=}" ;;
    fc.tz=*)       export TZ="${tok#fc.tz=}" ;;
    fc.lang=*)     export LANG="${tok#fc.lang=}" ;;
  esac
done
hostname "fc-${FC_SESSION}"
echo "127.0.0.1 localhost fc-${FC_SESSION}" > /etc/hosts
ip link set lo up
ip addr flush dev eth0
ip addr add "$FC_IP" dev eth0
ip link set eth0 up
ip route replace default via "$FC_GW"
if [[ ! -f /home/browser/.vnc/passwd ]]; then
  PW=$(openssl rand -hex 8)
  x11vnc -storepasswd "$PW" /home/browser/.vnc/passwd >/dev/null 2>&1
  printf '%s\n' "$PW" > /home/browser/.vnc/vnc-password.txt
  chown -R browser:browser /home/browser/.vnc
  chmod 600 /home/browser/.vnc/passwd /home/browser/.vnc/vnc-password.txt
  unset PW
  sync -f /home/browser/.vnc
fi
cd /home/browser
export DISPLAY=:99
runuser -u browser -- Xvfb :99 -screen 0 1440x900x24 -ac +extension GLX +render -noreset >/tmp/xvfb.log 2>&1 &
sleep 0.5
runuser -u browser -- openbox >/tmp/openbox.log 2>&1 &
runuser -u browser -- x11vnc -display :99 -rfbauth /home/browser/.vnc/passwd -listen 127.0.0.1 \
  -rfbport 5900 -forever -shared -noxdamage >/tmp/x11vnc.log 2>&1 &
runuser -u browser -- websockify --web=/usr/share/novnc 0.0.0.0:6080 127.0.0.1:5900 >/tmp/novnc.log 2>&1 &
BROWSER_LANG=${LANG%%.*}
runuser -u browser -- /usr/bin/chromium \
  --proxy-server="$FC_PROXY" \
  --proxy-bypass-list='<-loopback>' \
  --remote-debugging-address=127.0.0.1 \
  --remote-debugging-port=9222 \
  --user-data-dir=/home/browser/chromium-profile \
  --no-first-run --no-default-browser-check \
  --disable-background-networking --disable-component-update \
  --disable-default-apps --disable-extensions --disable-sync \
  --disable-gpu \
  --lang="${BROWSER_LANG/_/-}" \
  --window-size=1440,900 --window-position=0,0 --start-maximized \
  -- "$FC_STARTURL" >/tmp/chromium.log 2>&1 &
# Allow a cold guest more time; fail closed if Chromium does not start.
for _ in {1..120}; do
  curl -fsS http://127.0.0.1:9222/json/version >/dev/null 2>&1 && break
  sleep 0.25
done
curl -fsS http://127.0.0.1:9222/json/version >/dev/null
# Preserve the host CDP bridge, guest MCP and noVNC contracts.
runuser -u browser -- node -e 'const net=require("net");net.createServer(c=>{const u=net.connect(9222,"127.0.0.1");c.pipe(u);u.pipe(c);c.on("error",()=>u.destroy());u.on("error",()=>c.destroy());}).listen(9222,process.argv[1]);' \
  "${FC_IP%/*}" >/tmp/cdp-bridge.log 2>&1 &
runuser -u browser -- /opt/playwright-mcp/node_modules/.bin/playwright-mcp \
  --cdp-endpoint http://127.0.0.1:9222 --host 0.0.0.0 --port 8931 \
  --allowed-hosts '*' --shared-browser-context \
  --redact-url-params access_token,code,token,key,secret >/tmp/mcp.log 2>&1 &
for _ in {1..60}; do
  curl -sS -o /dev/null http://127.0.0.1:8931/mcp 2>/dev/null && break
  sleep 0.2
done
curl -sS -o /dev/null http://127.0.0.1:8931/mcp
curl -fsS http://127.0.0.1:6080/vnc.html >/dev/null
curl -fsS "http://${FC_IP%/*}:9222/json/version" >/dev/null
echo "FC_BROWSER_READY session=${FC_SESSION} ip=${FC_IP} proxy=${FC_PROXY}"
wait
INIT
chmod 0755 "$root/sbin/fc-init"
bash -n "$root/sbin/fc-init"
truncate -s "$IMAGE_SIZE" rootfs.ext4
mkfs.ext4 -q -F -d "$root" rootfs.ext4
e2fsck -fn rootfs.ext4
mv rootfs.ext4 ../rootfs.ext4
install -m 0644 "$SCRIPT_DIR/template.json" ../template.json
echo "Built Debian 13 Chromium template at $TMPL_DIR (TZ=$TZ_NAME, LANG=$LOCALE_NAME)."
