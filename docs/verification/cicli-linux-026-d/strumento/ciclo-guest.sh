#!/bin/bash
# Runs INSIDE the guest as the unprivileged user: one full cycle of an app through the launcher's
# NativeBackend (install the previous version, open, update, open, remove) and the synthetic user data
# check. The guest is disposable; the polkit rule that lets this user run `pkexec` exists only there.
# Usage: ciclo-guest.sh <id> <debian package, or - for an AppImage> <settle seconds> <window name regex>
set -euo pipefail
umask 022
id=${1:?id} pkg=${2:?package} settle=${3:-20} pattern=${4:-.}
here=$(cd "$(dirname "$0")" && pwd)
test "$(hostname)" = shift-launcher-qa
export XDG_RUNTIME_DIR=/run/user/$(id -u)
out=$here/out/$id
rm -rf "$out"; mkdir -p "$out"
exec > >(tee "$out/lifecycle.log") 2>&1
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
say "HOST $(uname -sm) $(. /etc/os-release; echo "$PRETTY_NAME") disk-avail-bytes=$(df -B1 --output=avail "$HOME" | tail -1)"
touch "$HOME/.shift-ax42-cycle-proof"
say "PROBE commit ${PROBE_COMMIT:-unknown} sha256 $(sha256sum "$here/linux-cycle" | cut -d" " -f1)"
printf 'Synthetic data should survive\n' > "$HOME/synthetic.txt"
mkdir -p "$HOME/.config/shift-synthetic"
printf '{"synthetic":"user setting"}\n' > "$HOME/.config/shift-synthetic/settings.json"
data() { (cd "$HOME" && sha256sum synthetic.txt .config/shift-synthetic/settings.json); }
data > "$out/user-data-before.txt"
say "DATA SHA-256 before"; sed "s/^/DATA /" "$out/user-data-before.txt"
check() { data > "$out/user-data-$1.txt"; cmp "$out/user-data-$1.txt" "$out/user-data-before.txt"; say "DATA SHA-256 $1 (equal to before)"; sed "s/^/DATA /" "$out/user-data-$1.txt"; }
probe=$here/linux-cycle
run() { timeout 1500 "$probe" "$id" "$1"; }
# An opening has the loopback only: some apps update themselves in place (DeepChat replaced its own AppImage with
# the newer one when it had the network), which would change the version under the test. The launcher's own
# steps (install, update, remove) keep the network.
show() {
    local status=0
    # SHIFT_LOT_NET=1 keeps the network for an app that cannot show a window without it (chaiNNer downloads its Python first).
    if [[ ${SHIFT_LOT_NET:-0} != 1 ]]; then sudo iptables -I OUTPUT 1 -m owner --uid-owner "$(id -u)" ! -o lo -j REJECT; fi
    OUT=$out PROBE=$probe timeout 1500 dbus-run-session -- bash "$here/mostra.sh" "$id" "$1" "$settle" "$pattern" || status=$?
    if [[ ${SHIFT_LOT_NET:-0} != 1 ]]; then sudo iptables -D OUTPUT -m owner --uid-owner "$(id -u)" ! -o lo -j REJECT; fi
    return "$status"
}
# The system refusing the permission (polkit says no): the job must fail, nothing may change, nothing may be
# reported as installed. The rule exists only here and only for these two steps.
deny() { printf 'polkit.addRule(function(action, subject) { if (subject.user == "%s") { return polkit.Result.NO; } });\n' "$(id -un)" | sudo tee /etc/polkit-1/rules.d/48-shift-qa-deny.rules > /dev/null; sleep 2; }
allow() { sudo rm -f /etc/polkit-1/rules.d/48-shift-qa-deny.rules; sleep 2; }
if [[ $pkg != - ]]; then deny; run refuse-install || { allow; exit 1; }; allow; fi
run install
if [[ $pkg != - ]]; then
    dpkg -L "$pkg" | sort > "$out/package-files.txt"
    dpkg-query -W -f='${Package} ${Version} ${Architecture}\n' "$pkg" > "$out/package-installed-old.txt"
    grep '\.desktop$' "$out/package-files.txt" | while IFS= read -r f; do if [[ -f $f ]]; then printf '== %s\n' "$f"; cat -- "$f"; fi; done > "$out/desktop-entry.txt"
else
    ls -la "$HOME/Applications" | tee "$out/applications-old.txt"
    for f in "$HOME"/.local/share/applications/*.desktop; do printf '== %s\n' "$f"; cat -- "$f"; done > "$out/desktop-entry.txt"
fi
show open-old
check after-open-old
if [[ $pkg != - ]]; then deny; run refuse-update || { allow; exit 1; }; allow; fi
run update
if [[ $pkg != - ]]; then dpkg-query -W -f='${Package} ${Version} ${Architecture}\n' "$pkg" > "$out/package-installed-new.txt"; else ls -la "$HOME/Applications" | tee "$out/applications-new.txt"; fi
check after-update
show open-new
check after-open-new
run remove
check after-remove
# What the app and the package left behind: apt `remove` keeps configuration files, by design.
if [[ $pkg != - ]]; then
    while IFS= read -r f; do if [[ -f $f || -L $f ]]; then echo "$f"; fi; done < "$out/package-files.txt" > "$out/package-files-left.txt"
else
    ls -A "$HOME/Applications" | wc -l | grep -qx 0
fi
find "$HOME" -mindepth 1 -not -path "$HOME/proof*" -not -path "$HOME/out*" -not -path "$HOME/.cache*" -not -path "$HOME/.ssh*" -not -path "$HOME/.local/share/shiftanything*" -not -path "$HOME/.local/state*" -not -path "$HOME/.bash*" -not -path "$HOME/.profile" -not -path "$HOME/.sudo*" -not -path "$HOME/.config/dconf*" -not -name 'linux-cycle' -not -name 'mostra.sh' -not -name 'xwd2png.py' -not -name 'ciclo-guest.sh' -not -name '.shift-ax42-cycle-proof' | sort > "$out/left-in-home-after-remove.txt"
say "PASS NATIVE CYCLE $id; DATA KEPT"
