#!/usr/bin/env bash
# Usage: envelope.sh <run-name> <it|en> <net|nonet>   (one fresh fixture folder per run)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
gui=/mnt/dati/lavori/shift-tauri-linux-gui.m0Wn3750
run=$1; lang=$2; net=$3
fix=$here/$run
mkdir -p "$fix/etc" "$fix/home" "$fix/screenshots"
umask 077
printf 'proof:x:%s:%s:proof:/fixture/home:/bin/bash\n' "$(id -u)" "$(id -g)" >"$fix/etc/passwd"
printf 'proof:x:%s:\n' "$(id -g)" >"$fix/etc/group"
dbus-uuidgen >"$fix/etc/machine-id"
cp "$here/inner.sh" "$fix/run.sh"
# A normal machine with the network down: certificates, resolver and host files are there, there is no route.
share=(--ro-bind /etc/ssl /etc/ssl --ro-bind /etc/ca-certificates /etc/ca-certificates \
  --ro-bind "$(realpath /etc/resolv.conf)" /etc/resolv.conf --ro-bind /etc/hosts /etc/hosts --ro-bind /etc/nsswitch.conf /etc/nsswitch.conf)
[[ $net == net ]] && share+=(--share-net)
timeout --signal=TERM 300s nice -n 10 \
bwrap --unshare-all "${share[@]}" --die-with-parent --new-session --clearenv \
  --setenv PATH /usr/bin:/bin:/usr/sbin:/sbin --setenv USER proof \
  --setenv LANG "$([[ $lang == it ]] && echo it_IT.UTF-8 || echo en_GB.UTF-8)" \
  --setenv SHIFT_UPDATE_CHECK_PROOF 1 --setenv WIDTH "${WIDTH:-}" \
  --ro-bind /usr /usr --ro-bind /usr/lib/x86_64-linux-gnu /host-libs \
  --ro-bind "$gui/overlay-libs" /usr/lib/x86_64-linux-gnu \
  --ro-bind "$gui/sdk" /opt/tauri-sdk \
  --dir /etc --ro-bind /etc/fonts /etc/fonts --ro-bind /etc/dbus-1 /etc/dbus-1 \
  --ro-bind "$fix/etc/passwd" /etc/passwd --ro-bind "$fix/etc/group" /etc/group --ro-bind "$fix/etc/machine-id" /etc/machine-id \
  --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
  --proc /proc --dev /dev --dir /run --tmpfs /tmp --dir /tmp/.X11-unix \
  --bind "$fix" /fixture --ro-bind "$APP" /opt/app \
  /usr/bin/dbus-run-session -- /usr/bin/bash /fixture/run.sh
