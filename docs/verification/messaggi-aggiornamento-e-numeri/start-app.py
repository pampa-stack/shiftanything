#!/usr/bin/env python3
"""start-app.py <it|en>: run the built app on Xvfb :97 with no network, with the sysroot's WebKit helper dir
placed at /usr/lib/x86_64-linux-gnu/webkit2gtk-4.1 (bwrap tmpfs over the lib dir, every host entry re-bound)."""
import os, subprocess, sys, time
S = "/tmp/claude-1000/-mnt-dati-orca-workspaces-shiftanything-messaggi-aggiornamento-e-numeri/4559f5b9-e2fc-4185-84a1-80ffbd6e76f9/scratchpad"
R = "/mnt/dati/lavori/sysroot-shift-46-39/root"
LIB = "/usr/lib/x86_64-linux-gnu"
args = ["bwrap", "--dev-bind", "/", "/", "--unshare-net", "--tmpfs", LIB]
for name in sorted(os.listdir(LIB)):
    path = f"{LIB}/{name}"
    if os.path.islink(path):
        args += ["--symlink", os.readlink(path), path]
    else:
        args += ["--ro-bind", path, path]
args += ["--ro-bind", f"{R}{LIB}/webkit2gtk-4.1", f"{LIB}/webkit2gtk-4.1"]
env = dict(os.environ)
for line in open(f"{S}/env.sh"):
    if line.startswith("export "):
        key, _, value = line[7:].strip().partition("=")
        env[key] = value.replace("$HOME", os.environ["HOME"]).replace("$PATH", env.get("PATH", ""))
env["DISPLAY"] = ":97"
lang = sys.argv[1]
profile = f"{S}/cap/profile-{lang}-{int(time.time())}"
args += ["dbus-run-session", "--", "/mnt/dati/lavori/target-shift-46-39/debug/shiftanything-tauri-proof", profile, lang]
os.execvpe("bwrap", args, env)
