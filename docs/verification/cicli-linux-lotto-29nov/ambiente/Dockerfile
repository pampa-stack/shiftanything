FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
# Guest for the Linux lifecycle cycles: Xvfb + xfwm4 and the libraries Electron, GTK and Qt AppImages load.
RUN apt-get update && apt-get install -y --no-install-recommends \
      xvfb xauth xdotool x11-utils x11-apps xfwm4 dbus dbus-x11 imagemagick python3 python3-pil ca-certificates xz-utils procps \
      fonts-noto-core fonts-noto-color-emoji fonts-dejavu-core \
      libgtk-3-0t64 libnss3 libasound2t64 libgbm1 libxss1 libxtst6 libatk-bridge2.0-0t64 libdrm2 libcups2t64 libsecret-1-0 libnotify4 \
      libxkbcommon-x11-0 libxcb-icccm4 libxcb-image0 libxcb-keysyms1 libxcb-render-util0 libxcb-xinerama0 libxcb-xkb1 libxcb-cursor0 \
      libegl1 libgl1 libglx-mesa0 libgl1-mesa-dri libvulkan1 mesa-vulkan-drivers libfuse2t64 \
      libwebkit2gtk-4.1-0 libayatana-appindicator3-1 libxdo3 libpulse0 libfontconfig1 libfreetype6 libsm6 libice6 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 1001 qa
USER qa
