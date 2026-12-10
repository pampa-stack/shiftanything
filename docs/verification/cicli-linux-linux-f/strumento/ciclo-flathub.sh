#!/usr/bin/env bash
# Ciclo nativo di una app Flathub su VPS1, senza VM e senza sudo: installa la revisione corrente (NativeBackend),
# la riporta alla revisione precedente firmata, la apre, aggiorna con NativeBackend, riapre, rimuove.
# Uso: ciclo-flathub.sh <id> <flatpak-id> <commit-precedente> <regex-titolo> [secondi] [tasto]
set -euo pipefail
app=$1 id=$2 old=$3 title=$4 settle=${5:-15} key=${6:-}
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/env.sh"
prof=$OSP/run/$app/home
out=$OSP/out/$app; rm -rf "$out" "$OSP/run/$app"; mkdir -p "$out" "$prof"/{data,config,cache,state,runtime}; chmod 700 "$prof/runtime"
export HOME=$prof XDG_DATA_HOME=$prof/data XDG_CONFIG_HOME=$prof/config XDG_CACHE_HOME=$prof/cache XDG_STATE_HOME=$prof/state XDG_RUNTIME_DIR=$prof/runtime
export FLATPAK_USER_DIR=$prof/data/flatpak FLATPAK_SYSTEM_DIR=$prof/system-flatpak FLATPAK_CONFIG_DIR=$prof/config/flatpak-system
export GSK_RENDERER=cairo LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 LP_NUM_THREADS=2
ref=app/$id/x86_64/stable
exec > >(tee "$out/lifecycle.log") 2>&1
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
say "HOST $(uname -sm) $(. /etc/os-release; echo "$PRETTY_NAME") flatpak $(flatpak --version) disk-avail-bytes=$(df -B1 --output=avail "$OSP" | tail -1)"
say "PROBE sha256 $(sha256sum "$NATIVE" | cut -d' ' -f1) commit ${PROBE_COMMIT:-unknown}"
printf 'Synthetic data should survive\n' > "$HOME/synthetic.txt"
mkdir -p "$HOME/.config/shift-synthetic"; printf '{"synthetic":"user setting"}\n' > "$HOME/.config/shift-synthetic/settings.json"
data() { (cd "$HOME" && sha256sum synthetic.txt .config/shift-synthetic/settings.json); }
data > "$out/user-data-before.txt"; say "DATA SHA-256 before"; sed 's/^/DATA /' "$out/user-data-before.txt"
check() { data > "$out/user-data-$1.txt"; cmp "$out/user-data-$1.txt" "$out/user-data-before.txt"; say "DATA SHA-256 $1 (equal to before)"; sed 's/^/DATA /' "$out/user-data-$1.txt"; }
verify_commit() { ostree --repo="$FLATPAK_USER_DIR/repo" show --gpg-verify-remote=flathub "$1" > "$out/$2.signature.txt"; grep -F 'Good signature' "$out/$2.signature.txt"; }

say "STEP install (NativeBackend)"
"$NATIVE" install "$app"
cur=$(flatpak info --user --show-commit "$ref"); echo "$cur" > "$out/current-commit"
say "CURRENT $app commit $cur"; verify_commit "$cur" current
flatpak info --user "$ref" | sed 's/^/INFO /' > "$out/current.info.txt"; grep -E 'Version|Runtime|Commit' "$out/current.info.txt" || true
test "$cur" != "$old"

say "STEP prior (flatpak update --commit)"
prior_runtime=$(flatpak remote-info --user --commit="$old" --show-runtime flathub "$ref")
[[ "$prior_runtime" =~ ^org\.(gnome|kde|freedesktop)\.Platform/x86_64/[[:digit:].-]+$ ]]
if ! flatpak info --user "runtime/$prior_runtime" >/dev/null 2>&1; then flatpak install --user --assumeyes --noninteractive flathub "runtime/$prior_runtime"; fi
echo "PREVIOUS runtime $prior_runtime"
flatpak update --user --assumeyes --noninteractive --commit="$old" "$ref"
test "$(flatpak info --user --show-commit "$ref")" = "$old"
verify_commit "$old" previous
flatpak info --user "$ref" | sed 's/^/INFO /' > "$out/previous.info.txt"; grep -E 'Version|Runtime|Commit' "$out/previous.info.txt" || true
"$NATIVE" external "$app"
loc=$(flatpak info --user --show-location "$ref")
manifest=$(find "$XDG_DATA_HOME" -name installed.json -print -quit); test -f "$manifest"
cp -- "$manifest" "$out/manifest-before-fixture.json"
python3 - "$manifest" "$loc" "$old" "$app" <<'PY'
import json, os, pathlib, sys
manifest, app_location, commit, app_id = sys.argv[1:]
path = pathlib.Path(manifest); state = json.loads(path.read_text()); record = state['flathub'][app_id]
info = os.stat(pathlib.Path(app_location) / 'deploy')
record.update(commit=commit, device=info.st_dev, inode=info.st_ino, modified_seconds=info.st_mtime_ns // 1_000_000_000, modified_nanos=info.st_mtime_ns % 1_000_000_000)
path.write_text(json.dumps(state) + '\n')
PY
mkdir -p "$HOME/.var/app/$id"; printf 'user profile data\n' > "$HOME/.var/app/$id/shift-profile-marker"
(cd "$HOME" && sha256sum ".var/app/$id/shift-profile-marker") > "$out/marker.sha256"

open_app() { # phase
    local phase=$1
    flatpak override --user --unshare=network --nofilesystem=host:reset --nosocket=system-bus --nosocket=session-bus --nosocket=wayland --socket=x11 --nodevice=all --nosocket=pulseaudio --nofilesystem=xdg-run/pipewire-0 --env=GSK_RENDERER=cairo --env=LIBGL_ALWAYS_SOFTWARE=1 --env=GDK_BACKEND=x11 --env=QT_QPA_PLATFORM=xcb --env=LP_NUM_THREADS=2 ${EXTRA_OVERRIDE:-} "$id"
    flatpak override --user --show "$id" > "$out/sandbox.txt"
    display=$((300 + $$ % 500)); export DISPLAY=:$display XAUTHORITY=$XDG_RUNTIME_DIR/xauth-$phase
    touch "$XAUTHORITY"; xauth -f "$XAUTHORITY" add "$DISPLAY" . "$(mcookie)"
    Xvfb "$DISPLAY" -auth "$XAUTHORITY" -screen 0 1440x1080x24 -nolisten tcp > "$out/$phase.xvfb.log" 2>&1 & local xpid=$!
    for _ in {1..40}; do xwininfo -root >/dev/null 2>&1 && break; sleep .2; done
    flatpak run --user --command=sh "$ref" -c 'readlink /proc/self/ns/net; cat /proc/net/dev' > "$out/$phase.network.txt" 2>&1 || true
    xsetroot -solid '#25415a'
    "$NATIVE" open "$app"
    [[ -n $key ]] && { sleep 6; xdotool key --clearmodifiers "$key" || true; echo "KEY $key" > "$out/$phase-keys.txt"; }
    local window=
    for _ in {1..220}; do
        xwininfo -root -tree > "$out/$phase.windows.txt"
        window=$(awk -v name="$title" 'tolower($0) ~ name && match($0, /[0-9]+x[0-9]+[+-]/) { split(substr($0,RSTART,RLENGTH-1),s,"x"); if (s[1]>=200 && s[2]>=150) print s[1]*s[2], $1 }' "$out/$phase.windows.txt" | sort -k1,1nr | head -1 | cut -d' ' -f2)
        if [[ -n $window ]] && xwininfo -id "$window" -stats | grep -q 'Map State: IsViewable'; then break; fi; window=; sleep .4
    done
    sleep "$settle"
    if [[ -z $window ]]; then say "NO_WINDOW $phase"; cp "$out/$phase.windows.txt" "$out/$phase.no-window-tree.txt"; flatpak kill "$id" >/dev/null 2>&1 || true; kill $xpid; return 1; fi
    xwininfo -id "$window" -stats > "$out/$phase.window.txt"; xprop -id "$window" WM_NAME WM_CLASS > "$out/$phase.properties.txt"
    xwd -silent -id "$window" -out "$out/$phase.xwd"; convert "xwd:$out/$phase.xwd" "$out/$phase.png"; rm -f "$out/$phase.xwd"
    say "GUI $phase window=$window $(tr '\n' ' ' < "$out/$phase.properties.txt")"
    flatpak kill "$id" >/dev/null 2>&1 || true; sleep 2; kill $xpid 2>/dev/null || true; wait $xpid 2>/dev/null || true
}
say "STEP open previous"; open_app previous; check after-open-old
say "STEP update (NativeBackend)"
"$NATIVE" update "$app"
test "$(flatpak info --user --show-commit "$ref")" = "$cur"; verify_commit "$cur" current-after-update
(cd "$HOME" && sha256sum -c "$out/marker.sha256"); check after-update
say "STEP open current"; open_app current; check after-open-new
say "STEP remove (NativeBackend)"
"$NATIVE" remove "$app"
if flatpak info --user "$ref" >/dev/null 2>&1; then say "FAIL still installed"; exit 4; fi
(cd "$HOME" && sha256sum -c "$out/marker.sha256"); check after-remove
find "$HOME/.local/share/applications" "$XDG_DATA_HOME/flatpak/exports/share/applications" -name "*$id*" 2>/dev/null | sort > "$out/menu-left.txt" || true; test ! -s "$out/menu-left.txt"
say "PASS NATIVE CYCLE $app; DATA KEPT"
