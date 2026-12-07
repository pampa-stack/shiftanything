#!/bin/bash
# Filee 2.5.0 in its portable folder asks, on the first start, whether to import the profile of an older
# install ("Import existing data" / "Start fresh"). The cycle answers "Start fresh" (the old profile stays
# where it is) so that the main window, with its version, is what the second capture shows.
# The mouse does not reach the window under Xvfb (xdotool clicks are ignored), the keyboard does: Tab walks
# Settings, Presets, Profiles, History, the two path boxes, then "Start fresh"; space presses it.
# Usage: filee-dopo.sh <phase> <window id>; runs inside the guest.
phase=$1 window=$2
[ "$phase" = open-new ] || exit 0
xdotool windowfocus "$window"
sleep 1
for _ in 1 2 3 4 5 6 7; do xdotool key Tab; sleep 0.3; done
xdotool key space
# 2.4.1 wrote startup and file-manager entries for this executable: the app asks whether to remove them
# ("Remove the previous startup and file-manager entries ... OK / Cancel"). OK is the default button.
sleep 4
# The question is a second, smaller window of the app: the smallest one that is visible.
confirm=
best=999999999
for candidate in $(xdotool search --onlyvisible --name Filee); do
    area=$(xwininfo -id "$candidate" | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h}')
    if (( area < best )); then best=$area confirm=$candidate; fi
done
xdotool windowfocus "$confirm"
sleep 1
# Tab reaches "Cancel", a second Tab "OK"; space presses it.
xdotool key Tab
sleep 0.3
xdotool key Tab
sleep 0.3
xdotool key space
