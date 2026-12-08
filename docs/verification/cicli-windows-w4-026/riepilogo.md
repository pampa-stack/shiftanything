# Censimento Windows x64 (lotto W4)

Schede: 618. Candidate: **63**.

| Motivo | Schede |
|---|---|
| già verificata su Windows x64 | 124 |
| già provata e non verificata, da non ripetere senza una causa nuova | 18 |
| server (self-hosted) o strumento senza finestra: criterio da decidere | 168 |
| il repository non è su GitHub: le release non si leggono da qui | 75 |
| pagina delle release non leggibile o senza release | 13 |
| tutte le release recenti sono pre-release | 10 |
| ha .exe, .msi o .zip Windows ma il nome non dice l'architettura (o la dice ambigua): può essere a 32 bit o ARM, non conta come x64 | 37 |
| nessun pacchetto Windows x64 nelle ultime release stabili | 99 |
| solo MSIX, APPX o 7z, formati che il launcher non installa | 1 |
| un pacchetto dello stesso tipo in una sola release stabile: manca la versione precedente per l'aggiornamento | 10 |
| candidata: pacchetto che dice di essere Windows x64 (x64, x86_64, x86-64, amd64) dello stesso tipo in due release stabili | 63 |

Candidate per tipo di pacchetto (dal nome del file; un `.exe` senza indicazioni va accertato scaricandolo): msi 3, setup_exe 17, exe 29, zip 14.
