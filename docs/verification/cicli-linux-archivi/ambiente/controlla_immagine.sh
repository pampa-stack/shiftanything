#!/bin/bash
# Checks that every library package in Dockerfile.min's STOCK list is part of a stock Ubuntu 24.04 desktop:
# the base image's packages plus what `apt-get install -s --no-install-recommends ubuntu-desktop-minimal` adds.
# Usage: controlla_immagine.sh   (needs docker and the network; prints the packages that are NOT stock)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
stock=$( { docker run --rm --network none ubuntu:24.04 dpkg-query -W -f='${Package}\n'; \
           docker run --rm --network host ubuntu:24.04 bash -c 'apt-get update -qq >/dev/null 2>&1; apt-get install -s --no-install-recommends ubuntu-desktop-minimal 2>/dev/null | awk "/^Inst /{print \$2}"'; } | sort -u)
list=$(sed -n 's/^ARG STOCK="\(.*\)"$/\1/p' "$here/Dockerfile.min")
bad=0
for package in $list; do
    grep -qx "$package" <<< "$stock" || { echo "NOT STOCK: $package"; bad=1; }
done
echo "stock packages in the desktop closure: $(wc -l <<< "$stock"); checked: $(wc -w <<< "$list"); not stock: $bad (0 = all stock)"
exit $bad
