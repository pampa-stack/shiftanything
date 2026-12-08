# Standard da script: «Installa» senza provare app per app (9 dicembre 2026)

## I criteri

Più di 1.000 stelle; ultima release stabile pubblicata da non più di 365 giorni (programmi stabili escono una o due
volte l'anno: con 180 giorni se ne scarterebbero di vivi; oltre un anno il pacchetto non è più stato ricostruito
per i sistemi di oggi); un pacchetto del programma della scheda per quel sistema e chip; digest SHA-256 pubblicato
da GitHub (e uguale a `SHA256SUMS` quando c'è); file che si scarica.

## Conteggi

App con «Installa» (`python3 tools/controllo_automatico.py counts`):

| Sistema | Prima | Dopo |
|---|---:|---:|
| Mac arm64 | 184 | 195 |
| Linux x64 | 351 | 361 |
| Windows x64 | 124 | 124 |

Passano lo standard, tra le non provate: Mac 95 su 366, Linux 31 su 265, Windows 125 su 419 (`esiti.json` dice per
ogni scheda perché sì o no). Il tasto c'è solo dove il launcher sa installare quel pacchetto: Linux solo AppImage,
Windows nessuno (manca un'installazione generica).

Le 95 letture Mac (`lettura-mac.json`): nessuna regola 15 (11 col tasto; 2 con la versione interna diversa dalla
release, 1 con l'identità di un'altra scheda, 1 provata nel frattempo), consenso senza Apple 35, programma senza
`.app` 12, licenza 7, installatore pkg 6, archivio nell'archivio 2, fuori 17.

`senza-app.json`: 158 schede senza un'app da installare, per chi le segna «repo» nel catalogo.

## Cosa legge il lavoro del consenso

In `auto-checked-platforms.json` ogni voce Mac con `rule` porta tag, file, `sha256`, `size`, formato e in `mac` ciò
che si è letto: `bundle_id`, `bundle_name`, `team` (solo se i controlli di Apple passano), `minimum_macos`, `inner`
(DMG dentro lo zip), `program` (programma nudo). Oggi non offrono niente.

## Prove

- Campione contro le pagine delle release: 30 su 30 (`campione.md`).
- Installazione e rimozione vere con il backend del launcher, in un profilo isolato, senza aprire le app: i 10
  AppImage col tasto (Linux, VPS2) e le 11 app Mac col tasto (MacBook Air; 4 ripetute dopo l'unione della #457).
  La prova ha trovato tre difetti corretti qui: pacchetto assente quando GitHub risponde solo con le pagine,
  versione interna diversa dalla release, identità già di un'altra ricetta.
- Non provato dal vivo: la finestra dell'app con il tasto, e il ripiego sulla versione controllata quando il
  progetto ne pubblica una più nuova.

## Da tenere in conto

Un esito vale 30 giorni: `build` va rilanciato almeno ogni mese (le letture Mac solo per i file cambiati), e il dato
arriva agli utenti con l'elenco firmato.
