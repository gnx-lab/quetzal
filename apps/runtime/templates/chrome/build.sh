#!/usr/bin/env bash
# Build the Chrome guest on an online Ubuntu x86_64 runner, not on the target.
set -euo pipefail
umask 022

if [[ $EUID != 0 || $(uname -sm) != 'Linux x86_64' ]]; then
  echo 'Building the Chrome guest requires root on Linux x86_64.' >&2
  exit 1
fi

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
BASE_DIR="${GNXBOX_DIR:-${FC_BROWSER_DIR:-/opt/firecracker-browser}}"
TMPL_DIR="$BASE_DIR/templates/chrome"
IMAGE_SIZE="${GNXBOX_IMAGE_SIZE:-4G}"
TZ_NAME="${GNXBOX_GUEST_TZ:-UTC}"
LOCALE_NAME="${GNXBOX_GUEST_LOCALE:-en_US.UTF-8}"
mkdir -p -- "$TMPL_DIR"
cd -- "$TMPL_DIR"
work=$(mktemp -d "$PWD/.build.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
cd -- "$work"

# Pin both root archives before extracting anything as root.
ubuntu=ubuntu-base-24.04.5-base-amd64.tar.gz
node=node-v22.24.0-linux-x64.tar.xz
curl -qfsSL --proto '=https' -o "$ubuntu" "https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/$ubuntu"
curl -qfsSL --proto '=https' -o "$node" "https://nodejs.org/dist/v22.24.0/$node"
sha256sum --check --strict <<'SUMS'
e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86  ubuntu-base-24.04.5-base-amd64.tar.gz
d97f6cf3dcda8aac8401ffc168b0e6b6debb387a10816752e40e4bc88de33fa2  node-v22.24.0-linux-x64.tar.xz
SUMS

root="$work/root"
mkdir "$root"
tar --numeric-owner -xzf "$ubuntu" -C "$root"
tar --no-same-owner -xJf "$node" -C "$root/usr/local" --strip-components=1

# Ubuntu Base has neither a CA bundle nor a resolver. Bootstrap HTTPS with
# packaged public CAs only; discard the build resolver before creating ext4.
cat /usr/share/ca-certificates/mozilla/*.crt > "$root/tmp/build-ca.crt"
awk '$1 == "nameserver" { print $1, $2 }' /etc/resolv.conf > "$root/etc/resolv.conf"
sed -i 's|^URIs: http:|URIs: https:|' "$root/etc/apt/sources.list.d/ubuntu.sources"
install -d -m 0755 "$root/etc/apt/keyrings"
curl -qfsSL --proto '=https' https://dl.google.com/linux/linux_signing_key.pub -o "$root/etc/apt/keyrings/google.asc"
echo 'deb [arch=amd64 signed-by=/etc/apt/keyrings/google.asc] https://dl.google.com/linux/chrome/deb/ stable main' \
  > "$root/etc/apt/sources.list.d/google-chrome.list"

# Keep package scripts out of the runner's environment, process list and /dev.
# The private mounts disappear on exit, including on a failed package install.
env -i PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin HOME=/root \
  DEBIAN_FRONTEND=noninteractive unshare --mount --pid --fork --uts --kill-child \
  /bin/bash -euo pipefail -s -- "$root" "$TZ_NAME" "$LOCALE_NAME" <<'BUILD'
root=$1
hostname gnxbox-build
mount -t proc proc "$root/proc"
mount -t tmpfs tmpfs "$root/dev"
for device in null zero full random urandom tty; do
  touch "$root/dev/$device"
  mount --bind "/dev/$device" "$root/dev/$device"
done
mkdir "$root/dev/pts" "$root/dev/shm"
mount -t devpts -o newinstance,ptmxmode=0666,mode=0620,gid=5 devpts "$root/dev/pts"
ln -s pts/ptmx "$root/dev/ptmx"
ln -s /proc/self/fd "$root/dev/fd"
exec chroot "$root" /bin/bash -euo pipefail -s -- "$2" "$3" <<'CHROOT'
# Never launch daemons or have Chrome configure another apt source in the chroot.
printf '#!/bin/sh\nexit 101\n' > /usr/sbin/policy-rc.d
chmod 0755 /usr/sbin/policy-rc.d
printf 'repo_add_once="false"\nrepo_reenable_on_distupgrade="false"\n' > /etc/default/google-chrome
apt=(apt-get -o Acquire::https::CaInfo=/tmp/build-ca.crt -o Acquire::Languages=none)
"${apt[@]}" update -qq --error-on=any
"${apt[@]}" install -y -qq --no-install-recommends \
  ca-certificates curl openssl iproute2 iputils-ping locales tzdata procps \
  dbus-x11 xvfb openbox x11vnc novnc websockify xauth xdotool \
  fonts-liberation fonts-noto-core fonts-noto-color-emoji fonts-dejavu-core \
  google-chrome-stable

ln -fs "/usr/share/zoneinfo/$1" /etc/localtime
dpkg-reconfigure -f noninteractive tzdata
locale-gen en_US.UTF-8 "$2"

# Playwright attaches to the installed Chrome over CDP, never downloads a browser.
mkdir -p /opt/playwright-mcp
cd /opt/playwright-mcp
PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm install --ignore-scripts --no-audit --no-fund @playwright/mcp@0.0.87
./node_modules/.bin/playwright-mcp --help >/dev/null
/usr/bin/google-chrome-stable --version
useradd -m -s /bin/bash browser
install -d -o browser -g browser -m 0700 /home/browser/chrome-profile /home/browser/.vnc

apt-get clean
rm -f /usr/sbin/policy-rc.d /etc/apt/sources.list.d/google-chrome.list /etc/apt/keyrings/google.asc \
  /etc/cron.daily/google-chrome /var/lib/dbus/machine-id /etc/machine-id
rm -rf /var/lib/apt/lists/* /root/.npm /tmp/* /var/tmp/*
find /var/log -type f -delete
: > /etc/resolv.conf
CHROOT
BUILD

# Quote build defaults separately so that the guest script and its command
# line are never interpreted by the build shell.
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
  # The host reads the backing ext4 image directly with debugfs. Flush the
  # generated files before starting the viewer or reporting the guest ready.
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

CHROME_LANG=${LANG%%.*}
runuser -u browser -- /usr/bin/google-chrome-stable \
  --proxy-server="$FC_PROXY" \
  --proxy-bypass-list='<-loopback>' \
  --remote-debugging-address=127.0.0.1 \
  --remote-debugging-port=9222 \
  --user-data-dir=/home/browser/chrome-profile \
  --no-first-run \
  --no-default-browser-check \
  --disable-background-networking \
  --disable-component-update \
  --disable-default-apps \
  --disable-extensions \
  --disable-sync \
  --disable-blink-features=AutomationControlled \
  --use-gl=angle \
  --use-angle=swiftshader \
  --enable-unsafe-swiftshader \
  --lang="${CHROME_LANG/_/-}" \
  --window-size=1440,900 \
  --window-position=0,0 \
  --start-maximized \
  -- "$FC_STARTURL" >/tmp/chrome.log 2>&1 &

for _ in {1..40}; do
  curl -fsS http://127.0.0.1:9222/json/version >/dev/null 2>&1 && break
  sleep 0.25
done
curl -fsS http://127.0.0.1:9222/json/version >/dev/null

# Expose Chrome CDP only on the isolated guest TAP IP for the host bridge.
runuser -u browser -- node -e 'const net=require("net");net.createServer(c=>{const u=net.connect(9222,"127.0.0.1");c.pipe(u);u.pipe(c);c.on("error",()=>u.destroy());u.on("error",()=>c.destroy());}).listen(9222,process.argv[1]);' \
  "${FC_IP%/*}" >/tmp/cdp-bridge.log 2>&1 &
runuser -u browser -- /opt/playwright-mcp/node_modules/.bin/playwright-mcp \
  --cdp-endpoint http://127.0.0.1:9222 \
  --host 0.0.0.0 \
  --port 8931 \
  --allowed-hosts '*' \
  --shared-browser-context \
  --redact-url-params access_token,code,token,key,secret >/tmp/mcp.log 2>&1 &

for _ in {1..30}; do
  curl -sS -o /dev/null http://127.0.0.1:8931/mcp 2>/dev/null && break
  sleep 0.2
done
curl -sS -o /dev/null http://127.0.0.1:8931/mcp

echo "FC_BROWSER_READY session=${FC_SESSION} ip=${FC_IP} proxy=${FC_PROXY}"
wait
INIT
chmod 0755 "$root/sbin/fc-init"
bash -n "$root/sbin/fc-init"

# Populate a fresh sparse filesystem from the cleaned tree. Deleted build inputs,
# resolver data and package caches never occupy even unallocated image blocks.
truncate -s "$IMAGE_SIZE" rootfs.ext4
mkfs.ext4 -q -F -d "$root" rootfs.ext4
e2fsck -fn rootfs.ext4
mv rootfs.ext4 ../rootfs.ext4
install -m 0644 "$SCRIPT_DIR/template.json" ../template.json
echo "Built Chrome template at $TMPL_DIR (TZ=$TZ_NAME, LANG=$LOCALE_NAME)."
