# Standard da script: «Installa» senza provare app per app (9 dicembre 2026)

## I criteri

Più di 1.000 stelle; ultima release stabile pubblicata da non più di 1.095 giorni (tre anni, decisione di Pampa del
9 dicembre; la soglia sta solo in `tools/standard_installabile.py`); un pacchetto del programma della scheda per quel
sistema e chip; digest SHA-256 pubblicato da GitHub (e uguale a `SHA256SUMS` quando c'è); file che si scarica.

## Conteggi

App con «Installa» (`python3 tools/controllo_automatico.py counts`):

| Sistema | Prima | Dopo |
|---|---:|---:|
| Mac arm64 | 184 | 195 |
| Linux x64 | 351 | 361 |
| Windows x64 | 124 | 243 |

Passano lo standard, tra le non provate:

| Sistema | Passano (365 giorni) | Passano (1.095) | con tasto | senza tasto |
|---|---:|---:|---:|---:|
| Mac arm64 (su 366) | 94 | 104 | 11 | 93 |
| Linux x64 (su 265) | 31 | 32 | 10 | 22 |
| Windows x64 (su 419) | 125 | 132 | 119 | 13 |

`esiti.json` dice per ogni scheda perché sì o no. Il tasto c'è solo dove il launcher sa installare quel pacchetto:
Linux solo AppImage, Windows setup `.exe` e zip portatile (installazione generica per utente, `crates/native/src/windows_generic.rs`). Senza tasto, tra i 132 che passano: 10 MSI (vedi sotto), ComfyUI e LosslessCut (`.7z`) e Nuclear (il tag `player@1.58.0` ha un carattere che il launcher non accetta).

Le 105 letture Mac (`lettura-mac.json`): nessuna regola 16 (11 col tasto; le altre per versione interna diversa dalla
release, identità di un'altra scheda o prova fatta nel frattempo), consenso senza Apple 41, programma senza `.app`
12, licenza 7, installatore pkg 6, archivio nell'archivio 2, fuori 21.

`senza-app.json`: 162 schede senza un'app da installare, per chi le segna «repo» nel catalogo.

## Windows: cosa vuol dire il tasto

Il tasto «Installa» su Windows installa **solo per l'utente**, senza elevazione, il pacchetto esatto dell'esito (tag, file e hash):
il tipo lo riconosce dal contenuto del file (NSIS, Inno Setup, zip), non dal nome; l'esito dice solo il formato (`SetupExe`,
`PortableZip`). Un installatore che chiede l'elevazione, scrive per macchina o non è di un tipo noto è **rifiutato con una
frase**, e quello che ha fatto si toglie. I dati si rigenerano dagli esiti già misurati con
`python3 tools/controllo_automatico.py windows-da-esiti` (nessuna richiesta di rete). Dal vivo, sulle candidate di prova: zip e
NSIS si installano e si rimuovono; tre MSI su tre sono stati rifiutati (1603 senza amministratore, o registrazione per macchina).
**Gli MSI non si offrono** (decisione dell'9 dicembre, AGENTS 15: non si mostra un tasto che dal vivo fallisce): `Msi` non è in `proven_kinds`
(`crates/core/src/auto_check.rs`) né in `PROVEN_KINDS` (`tools/controllo_automatico.py`), e i 10 esiti Msi restano in `esiti.json` senza tasto,
col motivo. Per riprenderli basta rimettere `Msi` nei due elenchi e rigenerare.

## Cosa legge il lavoro del consenso

In `auto-checked-platforms.json` ogni voce Mac con `rule` porta tag, file, `sha256`, `size`, formato e in `mac` ciò
che si è letto: `bundle_id`, `bundle_name`, `team` (solo se i controlli di Apple passano), `minimum_macos`, `inner`
(DMG dentro lo zip), `program` (programma nudo).

Dal 9 dicembre il launcher ha due regole, consenso senza Apple e licenza, per DMG e zip: Mac passa da 195 a 232 app
con «Installa». Programmi senza `.app`, `.pkg`, archivi tar e archivi annidati non offrono ancora niente. Cinque voci
con una versione interna diversa dalla release (dust3d, mandelbulber, nomacs, notepadnext, openutau) sono uscite dal
dato, e tre con un numero di versione che il launcher non legge (darktable, librecad, opentabletdriver). Uscita anche deskflow (dentro c'è «1.27.0.0»).

## Prove

- Campione contro le pagine delle release: 30 su 30 (`campione.md`).
- Installazione e rimozione vere con il backend del launcher, in un profilo isolato, senza aprire le app: i 10
  AppImage col tasto (Linux, VPS2) e le 11 app Mac col tasto (MacBook Air; 4 ripetute dopo l'unione della #457).
  La prova ha trovato tre difetti corretti qui: pacchetto assente quando GitHub risponde solo con le pagine,
  versione interna diversa dalla release, identità già di un'altra ricetta.
- Non provato dal vivo: la finestra dell'app con il tasto, e il ripiego sulla versione controllata quando il
  progetto ne pubblica una più nuova.

## Da tenere in conto

Un esito vale 30 giorni: dopo non offre niente e l'app installata non si aggiorna a un pacchetto non controllato. `build` va rilanciato almeno ogni mese (le letture Mac solo per i file cambiati), e il dato
arriva agli utenti con l'elenco firmato.
