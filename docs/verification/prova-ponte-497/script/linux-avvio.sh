#!/bin/bash
# dentro il contenitore, come root: prepara regola polkit, bus, Xvfb, avvia 0.24.0 come utente ubuntu
set -u
# Rifiuta di girare fuori dal contenitore usa e getta: scrive una regola polkit e avvia un bus di sistema.
[ "$(id -u)" = 0 ] && [ "$(hostname)" = shift-ponte-497 ] && [ -f /.dockerenv ] && [ "$(tr -d '\0' </proc/1/comm)" = sleep ] && dpkg-query -W shiftanything >/dev/null 2>&1 || { echo "RIFIUTO: non sono nel contenitore di prova shift-ponte-497"; exit 3; }
cat > /etc/polkit-1/rules.d/49-prova-ponte-497.rules <<'R'
// Contenitore usa e getta shift-ponte-497, utente ubuntu, solo questo programma di aggiornamento e solo la versione 0.26.0.
polkit.addRule(function(action, subject) {
    var command = action.lookup("command_line") || "";
    if (action.id == "org.freedesktop.policykit.exec" && subject.user == "ubuntu" &&
        action.lookup("program") == "/usr/bin/shiftanything" &&
        /^\/usr\/bin\/shiftanything --install-update-deb \/tmp\/\.tmp[A-Za-z0-9]+\/shiftanything\.deb [0-9a-f]{64} 0\.26\.0$/.test(command)) {
        return polkit.Result.YES;
    }
});
R
mkdir -p /run/dbus; dbus-daemon --system --fork 2>&1; sleep 1
(/usr/lib/polkit-1/polkitd --no-debug >/tmp/polkitd.log 2>&1 &) ; sleep 2
(Xvfb :99 -screen 0 1600x1000x24 >/tmp/xvfb.log 2>&1 &); sleep 2
su ubuntu -c 'mkdir -p /home/ubuntu/prof && cd /home/ubuntu && HOME=/home/ubuntu/prof XDG_CONFIG_HOME=/home/ubuntu/prof/.config XDG_DATA_HOME=/home/ubuntu/prof/.local/share XDG_CACHE_HOME=/home/ubuntu/prof/.cache DISPLAY=:99 nohup dbus-run-session -- /usr/bin/shiftanything >/home/ubuntu/app.log 2>&1 &'
sleep 25
echo "ora: $(date -u +%FT%TZ)"
pgrep -a shiftanything
