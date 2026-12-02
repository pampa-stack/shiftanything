#!/bin/bash
# Umi-OCR 2.1.4 -> 2.1.5 on Linux x64 through NativeBackend: install, open, update, reopen, remove.
# Copy of pro-371-beta-021-lot/termix/run.sh for the reviewed .tar.xz app folder.
set -euo pipefail
umask 077
build=$(cd "$(dirname "$0")" && pwd)
binary=$build/verify
test -x "$binary"
test "$(hostname)" = shift-launcher-qa
base=/var/tmp
id=umi-ocr
old=v2.1.4
new=v2.1.5
df -Pk "$base" | awk 'NR==2 {exit ($4 < 5*1024*1024)}'
SECONDS=0
scratch=$(mktemp -d "$base/shift-official-linux-profile.$id.XXXXXXXX")
proof=$build/proofs/$id
mkdir -p "$proof"
exec > >(tee "$proof/run.log") 2>&1
trap 'status=$?; rm -rf -- "$scratch"; test ! -e "$scratch"; printf "Temporary profile removed; test exit=%s\n" "$status"; exit "$status"' EXIT
printf 'HOST %s\nUTC %s\nPROFILE %s\n' "$(uname -sm)" "$(date -u -Is)" "$scratch"
mkdir "$scratch"/{home,data,config,cache,state,runtime,shots}
chmod 700 "$scratch/runtime"
printf 'synthetic user profile for %s\n' "$id" > "$scratch/config/profile-fingerprint.txt"
touch "$scratch/.shift-official-batch"
cp -- "$binary" "$scratch/verify"
# GitHub's answers for the two releases and the SHA-256 of the files downloaded for this cycle.
cp -- "$build/$id/"*.json "$build/$id/"*.sha256 "$scratch/"

cat > "$scratch/display.sh" <<'DISPLAY_SESSION'
#!/bin/bash
set -euo pipefail
phase=$1
old=$2
new=$3
mkdir -m 1777 /tmp/.X11-unix
export DISPLAY=:88
Xvfb "$DISPLAY" -screen 0 1280x800x24 -nolisten tcp -ac >/tmp/display.log 2>&1 &
xvfb=$!
trap 'kill "$xvfb" 2>/dev/null || true; wait "$xvfb" 2>/dev/null || true' EXIT
for ((i=0;i<35;i++)); do
    if xdotool getdisplaygeometry >/dev/null 2>&1; then break; fi
    sleep .2
done
xdotool getdisplaygeometry
xfwm4 --compositor=off >/tmp/xfwm4.log 2>&1 &
ulimit -c 0
/fixture/verify "$phase" "$old" "$new"
window=
for ((i=0;i<240;i++)); do
    while read -r wid; do
        title=$(xdotool getwindowname "$wid" 2>/dev/null) || continue
        class=$(xprop -id "$wid" WM_CLASS 2>/dev/null) || continue
        if [[ ${title,,} == *umi* || ${class,,} == *umi* ]]; then window=$wid; break; fi
    done < <(xdotool search --onlyvisible --name '.*' 2>/dev/null || true)
    if [[ -n $window ]]; then break; fi
    sleep .25
done
if [[ -n $window ]]; then
    printf 'X11_WINDOW phase=%s title=%s %s\n' "$phase" "$(xdotool getwindowname "$window")" "$(xprop -id "$window" WM_CLASS)"
    xdotool getwindowgeometry "$window"
    sleep "${SHIFT_QA_SETTLE:-2}"
    # With the app open, an update is refused before the download.
    if [[ $phase == launch-old ]]; then
        /fixture/verify update-open "$old" "$new"
    fi
else
    printf 'NO_APP_WINDOW phase=%s\n' "$phase"
    xwininfo -root -tree || true
fi
python3 - "$phase" <<'PYTHON'
import os, sys
from PIL import ImageGrab

ImageGrab.grab(xdisplay=os.environ["DISPLAY"]).save(f"/fixture/shots/{sys.argv[1]}.png")
PYTHON
test -n "$window" || exit 50
printf "X11_CAPTURED phase=%s\n" "$phase"
DISPLAY_SESSION

sandbox() {
    local mode=$1
    shift
    local extra=()
    case "$mode" in
        download) extra=(--share-net --ro-bind /etc/resolv.conf /etc/resolv.conf --ro-bind /etc/ssl/certs /etc/ssl/certs) ;;
    esac
    timeout --foreground -k 5s 900s bwrap --unshare-all --die-with-parent --new-session --clearenv \
        --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
        --ro-bind /etc/fonts /etc/fonts --ro-bind /etc/passwd /etc/passwd --ro-bind /etc/group /etc/group \
        --proc /proc --dev /dev --tmpfs /tmp --bind "$scratch" /fixture --chdir /fixture \
        --setenv PATH /usr/bin --setenv HOME /fixture/home --setenv USER shift-proof \
        --setenv XDG_CONFIG_HOME /fixture/config --setenv XDG_DATA_HOME /fixture/data \
        --setenv XDG_CACHE_HOME /fixture/cache --setenv XDG_STATE_HOME /fixture/state \
        --setenv XDG_RUNTIME_DIR /fixture/runtime --setenv TMPDIR /tmp --setenv LC_ALL C.UTF-8 \
        --setenv LIBGL_ALWAYS_SOFTWARE 1 --setenv SHIFT_QA_SETTLE "${SHIFT_QA_SETTLE:-2}" \
        --hostname shift-archive-fixture "${extra[@]}" -- "$@"
}

folder=$scratch/data/shiftanything/apps/$id
# The user's data the recipe keeps: the settings files and a plugin the user added.
snapshot_user_data() {
    (cd "$folder"; find UmiOCR-data/.settings UmiOCR-data/.pre_settings UmiOCR-data/themes.json UmiOCR-data/plugins/shift-qa-plugin -type f -print0 2>/dev/null | sort -z | xargs -0r sha256sum)
}
snapshot_prefs() {
    (cd "$scratch"; find config -type f -print0 | sort -z | xargs -0r sha256sum)
}

show_app() {
    local phase=$1 status=0
    sandbox display /usr/bin/dbus-run-session -- /usr/bin/bash /fixture/display.sh "$phase" "$old" "$new" || status=$?
    if [[ -s $scratch/shots/$phase.png ]]; then
        cp -- "$scratch/shots/$phase.png" "$proof/$phase.png"
    fi
    return "$status"
}

# With a library missing from the system (SHIFT_QA_ONLY_REFUSAL=1 after removing one of the 7
# packages), the install is refused before the download and nothing is written.
if [[ ${SHIFT_QA_ONLY_REFUSAL:-} == 1 ]]; then
    sandbox download /fixture/verify install-refused "$old" "$new"
    test ! -e "$folder"
    test ! -e "$scratch/data/applications"
    printf 'PASS %s install refused, nothing downloaded or installed\n' "$id"
    exit 0
fi
sandbox download /fixture/verify install "$old" "$new"
mapfile -t entries < <(find "$scratch/data/applications" -name "*.desktop" -type f)
(( ${#entries[@]} == 1 ))
desktop=${entries[0]}
tee "$proof/desktop-install.txt" < "$desktop"
grep -qxF "Exec=\"/fixture/data/shiftanything/apps/$id/umi-ocr.sh\" %F" "$desktop"
icon=$scratch/data/icons/hicolor/128x128/apps/ai.storyteller.$id.png
grep -qxF "Icon=ai.storyteller.$id" "$desktop"
test -s "$icon"
gui_old=0
show_app launch-old || gui_old=$?
ls -la "$folder/UmiOCR-data" | tee "$proof/data-after-first-open.txt"
# Opened with the user's home, as the menu entry does: no home folder inside the app folder.
test ! -e "$folder/home"
test -s "$folder/UmiOCR-data/.settings"
# A plugin of the user's and a theme file: the update and the removal must leave both alone.
mkdir -p "$folder/UmiOCR-data/plugins/shift-qa-plugin"
printf 'synthetic plugin kept by the launcher\n' > "$folder/UmiOCR-data/plugins/shift-qa-plugin/README.txt"
test -e "$folder/UmiOCR-data/themes.json" || printf '{"shift-qa": "synthetic theme file"}\n' > "$folder/UmiOCR-data/themes.json"
# A setting the user changes: the interface language (Global Settings), kept in .pre_settings.
python3 -I - "$folder/UmiOCR-data/.pre_settings" <<'PYTHON'
import json, sys
path = sys.argv[1]
with open(path, encoding="utf-8") as f:
    settings = json.load(f)
settings["i18n"] = "ja_JP"
with open(path, "w", encoding="utf-8") as f:
    json.dump(settings, f, ensure_ascii=False, indent=4)
PYTHON
snapshot_user_data | tee "$proof/user-data-before-update.txt"
snapshot_prefs > "$proof/profile-before-update.txt"
test "$(wc -l < "$proof/user-data-before-update.txt")" -ge 4
sandbox download /fixture/verify update "$old" "$new"
snapshot_user_data | tee "$proof/user-data-after-update.txt"
cmp "$proof/user-data-before-update.txt" "$proof/user-data-after-update.txt"
snapshot_prefs > "$proof/profile-after-update.txt"
cmp "$proof/profile-before-update.txt" "$proof/profile-after-update.txt"
tee "$proof/desktop-update.txt" < "$desktop"
cmp "$proof/desktop-install.txt" "$proof/desktop-update.txt"
gui_new=0
show_app launch || gui_new=$?
# The update opened with the language chosen before it.
python3 -I -c 'import json, sys; sys.exit(json.load(open(sys.argv[1], encoding="utf-8"))["i18n"] != "ja_JP")' "$folder/UmiOCR-data/.pre_settings"
snapshot_user_data | tee "$proof/user-data-before-uninstall.txt"
sandbox isolated /fixture/verify uninstall "$old" "$new"
test ! -e "$desktop"
test ! -e "$icon"
snapshot_user_data | tee "$proof/user-data-after-uninstall.txt"
cmp "$proof/user-data-before-uninstall.txt" "$proof/user-data-after-uninstall.txt"
(cd "$folder"; find . | sort) | tee "$proof/left-after-uninstall.txt"
test ! -e "$folder/umi-ocr.sh"
test ! -e "$folder/UmiOCR-data/py_src"
printf 'PASS %s install, open, update, reopen, uninstall, user data kept; GUI old exit=%s, new exit=%s\n' "$id" "$gui_old" "$gui_new"
printf "Elapsed seconds: %s\n" "$SECONDS"
(( gui_old == 0 && gui_new == 0 ))
