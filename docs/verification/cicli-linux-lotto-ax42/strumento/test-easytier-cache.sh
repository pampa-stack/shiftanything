#!/bin/bash
# Run as the desktop user of the disposable Ubuntu guest with passwordless sudo.
# The probe and the window are fixtures. The filesystem, UIDs and inventory are real.
set -euo pipefail
[[ $(hostname) == shift-launcher-qa && $(id -u) != 0 ]]
here=$(cd "$(dirname "$0")" && pwd)
fixture=$(mktemp -d "$HOME/shift-cache-test.XXXXXXXX")
trap 'sudo -n rm -rf --one-file-system -- "$fixture"' EXIT
export HOME=$fixture/personal SHIFT_LOT_NET=1
export XDG_CACHE_HOME=$HOME/.cache
mkdir -p "$HOME/proof" "$XDG_CACHE_HOME/mesa_shader_cache" "$fixture/tool"
printf 'existing shader\n' > "$XDG_CACHE_HOME/mesa_shader_cache/keep"
touch "$HOME"/proof/easytier-{old,new}.{json,sha256}
cp "$here/ciclo-guest.sh" "$fixture/tool"
cat > "$fixture/tool/linux-cycle" <<'PROBE'
#!/bin/bash
set -eu
mkdir -p "$HOME/Applications" "$HOME/.local/share/applications"
touch "$HOME/.local/share/applications/test.desktop"
PROBE
chmod +x "$fixture/tool/linux-cycle"
cat > "$fixture/tool/mostra.sh" <<'WINDOW'
#!/bin/bash
set -eu
# EasyTier passes HOME to its privileged process. Model a shader write after that handoff.
leaf=$HOME/.cache/mesa_shader_cache/ab
sudo -n install -d -m 0700 "$leaf"
sudo -n touch "$leaf/shader"
[[ $(stat -c '%u:%a' "$leaf") == 0:700 && ! -x $leaf ]]
printf '%s\n' "$HOME" > "$OUT/window-home"
# Model a helper that outlives the window and can still write to HOME.
exec 8>"$OUT/writer.lock"
flock -s 8
sleep 60 </dev/null >/dev/null 2>&1 &
exit "$(cat "$PROBE.status")"
WINDOW

for expected in 0 42; do
    status=0
    printf '%s\n' "$expected" > "$fixture/tool/linux-cycle.status"
    bash "$fixture/tool/ciclo-guest.sh" easytier - || status=$?
    [[ $status == "$expected" ]] || { echo "cycle exit $status, expected $expected" >&2; exit 1; }
    out=$fixture/tool/out/easytier
    if [[ $expected == 0 ]]; then
        grep -Eq '^0:[0-9]+ 700 home/\.cache/mesa_shader_cache/ab$' "$out/proof-home-after-remove.txt"
    fi
    proof_home=$(cat "$out/window-home")
    flock -n -x "$out/writer.lock" true
    [[ ! -e $proof_home && ! -e $XDG_CACHE_HOME/mesa_shader_cache/ab ]]
    [[ $(cat "$XDG_CACHE_HOME/mesa_shader_cache/keep") == 'existing shader' ]]
    find "$HOME" -print > /dev/null
    echo "PASS window exit $expected: test home removed, personal cache traversable"
done
