# Canale Windows, 13 dicembre 2026

Misura sul commit `97271850` di main. Il controllo usa il manifest x64 di Microsoft,
la release stabile del repository della scheda e il suo asset esatto. Il digest
dell'API GitHub deve coincidere con il manifest. Se manca, il controllo riusa
l'hash in streaming del lotto C. Per gli MSI riusa la lettura delle proprietà del
pacchetto. Il download temporaneo dell'MSI viene eliminato al termine della lettura.

La misura ha aggiunto 17 offerte a schede già presenti e due offerte con nuove
schede, Clippy e OpenChatCut. I testi bilingui vengono da `tools/schede_importate.py`,
usando la categoria ricavata dai sommari dei manifest [Clippy](https://github.com/microsoft/winget-pkgs/tree/master/manifests/0/0-don/clippy)
e [OpenChatCut](https://github.com/microsoft/winget-pkgs/tree/master/manifests/0/0xsline/OpenChatCut).
I metadati dei manifest sono distribuiti con [licenza MIT](https://github.com/microsoft/winget-pkgs/blob/master/LICENSE).

| Motivo di esclusione | Schede |
| --- | ---: |
| Nessun abbinamento con l'indice | 174 |
| Repository GitHub assente | 75 |
| Architettura diversa da x64 | 63 |
| URL fuori dalle release GitHub della scheda | 61 |
| Ambito utente non dimostrato | 42 |

Una scheda esclusa conta una volta per motivo. Può avere più motivi se il
manifest propone più installer. Le schede che già offrono Installa su Windows
sono escluse dalla misura. Il lotto candidati è il JSONL winget del giro #575.
Il rapporto distingue i quattro candidati con pacchetto verificato dai due
che passano anche i controlli di licenza al tag e di redazione.

```sh
python3 tools/catalogo_winget.py --cache "$cache" --report "$report" \
  --candidates "$winget_jsonl" --controls docs/verification/canali-terzi/winget/controlli-agente.json
```

Per aggiornare i dati del checkout si aggiunge `--apply`. La misura e il
confronto sotto sono verifiche statiche. I setup Windows non sono stati eseguiti.

## Dopo la #627

Partendo dal commit `4bcbb1c0` di main, `install_key_counts` passa da 545 a
564 offerte Windows. Ho ricalcolato le 19 offerte già revisionate contro
la nuova base. Clippy conserva la scheda della #627, con l'ID
`io-github-0-don-clippy`. OpenChatCut resta l'unica nuova scheda rispetto
a questa base. Le esclusioni e il campione sotto si riferiscono alla
misura iniziale.

## Campione di 20

Ordine deterministico per hash dell'identificativo, fra i pacchetti verificati.
Per ciascuno ho riletto il manifest e l'API della release ufficiale. L'asset
coincide per URL, dimensione e SHA-256. La selezione include DBFlux e
DesktopTileLauncher, i cui pacchetti passano i controlli, mentre le schede
restano fuori rispettivamente per la licenza al tag e la categoria bilingue.

| Scheda | Manifest | Release ufficiale | Tipo | SHA-256 |
| --- | --- | --- | --- | --- |
| gitify | [Gitify.Gitify 8.3.0](https://github.com/microsoft/winget-pkgs/blob/master/manifests/g/Gitify/Gitify/8.3.0/Gitify.Gitify.installer.yaml) | [v8.3.0](https://github.com/gitify-app/gitify/releases/tag/v8.3.0) | nullsoft | `26ef09708bc92006636ac7e41ee29dafc1940f5c4a80b4b796b4b7205661093a` |
| winget:0xErwin1.DBFlux | [0xErwin1.DBFlux 0.12.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/0/0xErwin1/DBFlux/0.12.1/0xErwin1.DBFlux.installer.yaml) | [v0.12.1](https://github.com/0xErwin1/dbflux/releases/tag/v0.12.1) | zip | `ac986fb183d18a83151ef62a36b0110400c3db30bac743d29b978186ae422d56` |
| openworker | [AndrewNg.OpenWorker 0.3.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/a/AndrewNg/OpenWorker/0.3.1/AndrewNg.OpenWorker.installer.yaml) | [v0.3.1](https://github.com/andrewyng/openworker/releases/tag/v0.3.1) | nullsoft | `fab613ed5565708140ff93514a85a49077f46b9d067bbcddec484f32fc9f896b` |
| session | [Session.Session 1.18.5](https://github.com/microsoft/winget-pkgs/blob/master/manifests/s/Session/Session/1.18.5/Session.Session.installer.yaml) | [v1.18.5](https://github.com/session-foundation/session-desktop/releases/tag/v1.18.5) | nullsoft | `60ed125a4a35ed5b3ea0a33304b97f3dd070cabc4d038e1a870ba3c65329deb1` |
| ipfs-desktop | [IPFS.IPFS-Desktop 0.50.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/i/IPFS/IPFS-Desktop/0.50.1/IPFS.IPFS-Desktop.installer.yaml) | [v0.50.1](https://github.com/ipfs/ipfs-desktop/releases/tag/v0.50.1) | nullsoft | `d5923409b965085d324376a385e275ae3407b2ac3613da0d663ebbb4f60248e0` |
| panwriter | [mb21.panwriter 0.8.10](https://github.com/microsoft/winget-pkgs/blob/master/manifests/m/mb21/panwriter/0.8.10/mb21.panwriter.installer.yaml) | [v0.8.10](https://github.com/mb21/panwriter/releases/tag/v0.8.10) | nullsoft | `df2d6b952556e437bdc78037f1e19772eb0343ba46adb849a4bd5004acfcddf0` |
| whalebird | [h3poteto.whalebird-desktop 6.3.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/h/h3poteto/whalebird-desktop/6.3.1/h3poteto.whalebird-desktop.installer.yaml) | [v6.3.1](https://github.com/h3poteto/whalebird-desktop/releases/tag/v6.3.1) | nullsoft | `228d71b34bac13300484aff8e31ddf2c29f66ca538b0ea036f752e6b308691d1` |
| mqttx | [EMQ.MQTTX 1.13.3](https://github.com/microsoft/winget-pkgs/blob/master/manifests/e/EMQ/MQTTX/1.13.3/EMQ.MQTTX.installer.yaml) | [v1.13.3](https://github.com/emqx/MQTTX/releases/tag/v1.13.3) | nullsoft | `3609ffa2a63f3e558dabd1d2755024738714dd243924aa44825a21f74b65f9cd` |
| altsnap | [AltSnap.AltSnap 1.68](https://github.com/microsoft/winget-pkgs/blob/master/manifests/a/AltSnap/AltSnap/1.68/AltSnap.AltSnap.installer.yaml) | [1.68](https://github.com/RamonUnch/AltSnap/releases/tag/1.68) | nullsoft | `daa8642e36097d6e05e27fe32dfdc6b8cca0ccdadb6d2499d81d6368d58ecd50` |
| agent-orchestrator | [OrchestratorInc.AgentOrchestrator 0.16.0](https://github.com/microsoft/winget-pkgs/blob/master/manifests/o/OrchestratorInc/AgentOrchestrator/0.16.0/OrchestratorInc.AgentOrchestrator.installer.yaml) | [v0.16.0](https://github.com/OrchestratorInc/agent-orchestrator/releases/tag/v0.16.0) | nullsoft | `c4c64a4b4de8b85052d4a55455199f7ec92b683f5d8618c173a69a6114868eb6` |
| vieb | [Jelmerro.Vieb 12.12.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/j/Jelmerro/Vieb/12.12.1/Jelmerro.Vieb.installer.yaml) | [12.12.1](https://github.com/Jelmerro/Vieb/releases/tag/12.12.1) | nullsoft | `34d5fc24084f2d162ac12c532fb0b37a960fd0c921a4387aa9e46b7405532838` |
| iloader | [nabdev.iloader 2.4.3](https://github.com/microsoft/winget-pkgs/blob/master/manifests/n/nabdev/iloader/2.4.3/nabdev.iloader.installer.yaml) | [v2.4.3](https://github.com/nab138/iloader/releases/tag/v2.4.3) | nullsoft | `e43e3eb688df47307f3b769cac460cb743d8709368f4f8bb27d93afe7dc731aa` |
| winget:108thecitizen.DesktopTileLauncher | [108thecitizen.DesktopTileLauncher 0.3.5](https://github.com/microsoft/winget-pkgs/blob/master/manifests/1/108thecitizen/DesktopTileLauncher/0.3.5/108thecitizen.DesktopTileLauncher.installer.yaml) | [v0.3.5](https://github.com/108thecitizen/DesktopTileLauncher/releases/tag/v0.3.5) | zip | `515c8120f106b96a96fd09982265ce26078b58063916d10c6f03612a88d5aa4d` |
| opencomic | [OleguerLlopart.OpenComic 2.0.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/o/OleguerLlopart/OpenComic/2.0.1/OleguerLlopart.OpenComic.installer.yaml) | [v2.0.1](https://github.com/ollm/OpenComic/releases/tag/v2.0.1) | nullsoft | `69e26a3daa1c3c0a88aae9d4e2ca5edca604eac6143662b3005b34179e97f368` |
| breaktimer | [TomWatson.BreakTimer 2.0.3](https://github.com/microsoft/winget-pkgs/blob/master/manifests/t/TomWatson/BreakTimer/2.0.3/TomWatson.BreakTimer.installer.yaml) | [v2.0.3](https://github.com/tom-james-watson/breaktimer-app/releases/tag/v2.0.3) | nullsoft | `61122518bb6de92413a9dd06df2e7fe55fdf15479812e52e11dbb44334bee4d9` |
| clippy | [0-don.clippy 1.7.16](https://github.com/microsoft/winget-pkgs/blob/master/manifests/0/0-don/clippy/1.7.16/0-don.clippy.installer.yaml) | [v1.7.16](https://github.com/0-don/clippy/releases/tag/v1.7.16) | nullsoft | `9346c8045ff77d7a3fa65f633958e856ee45478b030e84aa50c25ecd764dfa2a` |
| winc | [DEEIX-AI.Winc 0.2.991](https://github.com/microsoft/winget-pkgs/blob/master/manifests/d/DEEIX-AI/Winc/0.2.991/DEEIX-AI.Winc.installer.yaml) | [v0.2.991](https://github.com/DEEIX-AI/Winc/releases/tag/v0.2.991) | nullsoft | `76abc0c6f2b9ec20d24debd9f1c74cc0b0ce8c34a1f1ea7037267b9cb4eab9c1` |
| lx-music | [lyswhut.lx-music-desktop 2.12.7](https://github.com/microsoft/winget-pkgs/blob/master/manifests/l/lyswhut/lx-music-desktop/2.12.7/lyswhut.lx-music-desktop.installer.yaml) | [v2.12.7](https://github.com/lyswhut/lx-music-desktop/releases/tag/v2.12.7) | nullsoft | `bd71c6c5438fdedef6bfee81e6ccc2a3ffaea768c47c87aaf4e40f3010dc0e04` |
| open-webui | [OpenWebUI.OpenWebUI 0.1.4](https://github.com/microsoft/winget-pkgs/blob/master/manifests/o/OpenWebUI/OpenWebUI/0.1.4/OpenWebUI.OpenWebUI.installer.yaml) | [v0.1.4](https://github.com/open-webui/desktop/releases/tag/v0.1.4) | nullsoft | `a5bfe726d1eb84de87e3d093d8e3db6bccc385545a07b755c9ac4efa28131e5c` |
| openchatcut | [0xsline.OpenChatCut 0.2.17](https://github.com/microsoft/winget-pkgs/blob/master/manifests/0/0xsline/OpenChatCut/0.2.17/0xsline.OpenChatCut.installer.yaml) | [v0.2.17](https://github.com/0xsline/OpenChatCut/releases/tag/v0.2.17) | nullsoft | `6e6a2d76f2d9bfceb1782ddb1dbef62d955cb55321af18525a389fa16abf9906` |
