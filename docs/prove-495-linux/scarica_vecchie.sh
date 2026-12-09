#!/bin/bash
# Scarica da github.com (pagine web, non API) le versioni vecchie e controlla lo SHA-256 pubblicato da GitHub.
set -u
cd "$(dirname "$0")"
get() { # repo tag file sha
  curl -sSL -m 900 -o "scarichi/$3" "https://github.com/$1/releases/download/$2/$3" || { echo "ERR $3"; return; }
  got=$(sha256sum "scarichi/$3" | cut -d' ' -f1)
  if [ "$got" = "$4" ]; then echo "OK $3 $got"; cp "scarichi/$3" "home/Applications/$3"; chmod +x "home/Applications/$3"; else echo "SHA DIVERSO $3 $got atteso $4"; fi
}
get hsr88/mouzi v0.2.0 Mouzi_0.2.0_amd64.AppImage 37395bf8b1b2f7b612c21258a05683b55baf7c04075414a84318abfd324d539e
get cjpais/Handy v0.10.2 Handy_0.10.2_amd64.AppImage 17c5f1a4a33f9c4c5c234a084cc0aaf766f3a5b62662e02d70e51161800ace17
get storytold/photocraft v0.24.3 photocraft-0.24.3-linux-x86_64.AppImage d1b2cc99ccabc8f9633f982df79fa7d16a93120ab6b7104b5256d07405ac6cb7
