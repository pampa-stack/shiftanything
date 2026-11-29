# Critica del piano (fase 4)

Fatta da una sessione Claude nuova, sola lettura, con occhio di sicurezza. Modello dichiarato dalla
sessione: **Claude Opus 5.5**. Autore del piano: Claude Sonnet 5.5. Codex non usato (senza quota
fino al 3 dic). Il testo integrale è incollato come commento nella PR #100. 25 punti, 1 di
essi cambia la strada (21). Cosa ne ho fatto:

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 1 | Alta | Una scheda nuova con l'id di una ricetta che c'è già (`materialcraft`: ricetta nativa senza scheda) si installerebbe | **Accettato** e verificato (`catalog.toml`: 19 ricette native, 1 senza scheda). Id nuovo rifiutato se è in `NATIVE_APPS` (anche `former_ids`), `flathub::IDS` o `hosted_catalog`. `Request::validate`, `approved_catalog_identity`, `has_recipe` e le installazioni leggono solo `curated::bundled()`. Test con `materialcraft`. |
| 2 | Alta | Campo modificabile assente nell'incorporata (es. `popularity: null`) → il file ne aggiunge uno con link a scelta | **Accettato**: assente o `null` nell'incorporata = bloccato. `stars.source` e `popularity.*` bloccati sempre. |
| 3 | Alta | «Dentro la repo» si aggira con `..`, `%2e%2e`, maiuscole; `release.source` ammette `…/releases/download/…` | **Accettato**: `link_ok` rifiuta `.`/`..`/`%2e`/`%2f`/`%5c`, backslash, caratteri fuori da un insieme stretto; repo senza maiuscole; `release.source` solo `<repo>/releases` o `<repo>/releases/tag/<x>`. Test con i 4 link. |
| 4 | Alta | Scheda nuova con `website` libero come «fonte ufficiale»: trampolino verso malware | **Accettato**: nelle schede nuove release, distribuzione, licenza, piattaforme, agente e media solo dentro la repo, `flathub.org`, `formulae.brew.sh`; mai l'host del `website`. `website` solo come link secondario; la scheda dice «Aggiunta online, non ancora verificata». |
| 5 | Alta | Chiave rubata → `sequence = u64::MAX` congela l'elenco | **Accettato**: v2 con `sequence = AAAAMMGGnn` coerente con `date`, e `date` al massimo domani. Il file legittimo del giorno dopo vince. Orologio indietro di oltre un giorno: il file si rifiuta («data nel futuro»). |
| 6 | Media | Immagini di una scheda nuova da qualunque repo GitHub | **Accettato**: scheda nuova: logo e catture solo su `raw.githubusercontent.com/<owner>/<repo>/` e `github.com/<owner>/<repo>/` della sua repo; altrimenti scartata. |
| 7 | Media | `innerHTML` e `h` basta una dimenticanza; CSS iniettato; `withGlobalTauri` | **Accettato**: `cards.js` costruisce con `createElement`/`textContent`/`setAttribute`, niente `innerHTML`, niente dati in `class`/`style`, `href` solo https dopo `link_ok` di Rust. Test: nessun `innerHTML`/`insertAdjacentHTML`/`outerHTML` nel file; prova con un motore vero (Chromium headless, `--dump-dom`) su testi ostili, senza dipendenze nuove. |
| 8 | Media | Id come `__proto__` | **Accettato**: id nuovi `^[a-z0-9][a-z0-9-]{1,63}$` e fuori dai nomi di `Object.prototype`. |
| 9 | Media | Link con virgola a `explorer.exe` | **Accettato**: nessuna virgola, `;`, `!`, `$`, `(`, `)`, `*`, `[`, `]`, `'` nei link da remoto. Windows: **non provato** (scritto). |
| 10 | Media | Impersonazione: nomi, repo doppi, caratteri confondibili | **Accettato**: nome e autore delle schede nuove solo caratteri latini (ASCII, Latin-1, Latin Extended-A/B) e punteggiatura comune; niente controllo, larghezza zero, inversione del testo, U+2028/9; nome normalizzato (NFKC, minuscolo, solo lettere e cifre) diverso da ogni altro; repo diversa da ogni altra (senza maiuscole); host `xn--` vietati. |
| 11 | Alta | Edizione incorporata più vecchia dei dati: testi che tornano indietro, «scartate» false, tutte «cambiate» col flusso giornaliero | **Accettato in parte**: le schede del file si applicano solo se la sua `sequence` è maggiore di quella incorporata; la `sequence` del v2 sale a `build` (pubblicazione/uscita), non a ogni PR. **Non** accetto il test Rust che fa coincidere edizione e `curated.json` a ogni PR: farebbe litigare ogni PR sul catalogo e il flusso giornaliero sul file dell'edizione (lezione della #95). Al suo posto `catalogo_remoto.py check --release`, da lanciare all'uscita (`docs/catalogo-remoto.md`). |
| 12 | Media | Senza v2 l'app nuova perde gli aggiornamenti del v1 | **Non accetto il ripiego sul v1**, scritto nei rischi: il v2 è un sovrainsieme del v1 e `build` li produce insieme. Procedura: v2 pubblicato prima dell'uscita (`docs/catalogo-remoto.md`). Con v2 assente o rifiutato l'app usa copia salvata o incorporato, con il motivo nella barra. |
| 13 | Alta | Una scheda disegnata male spegne tutte le installazioni (`native.js` si ferma) | **Accettato**: ogni scheda in un suo `try`; `cards.js` pubblica gli id disegnati; `native.js` toglie dal confronto quelli mancanti e lo dice nella barra. |
| 14 | Media | Confronto su JSON grezzo; chiavi sconosciute; chiavi doppie | **Accettato, con una scelta**: scheda incorporata = incorporata + sovrascrittura dei soli percorsi modificabili; l'identità (`id`, `name`, `repo`, `distribution`, `delivery`) si confronta e se differisce la scheda si scarta; per gli altri campi bloccati il valore del file si **ignora** invece di scartare la scheda (una versione più nuova del catalogo li cambia ogni giorno: scartare darebbe «scartate» false a ogni avvio di un'app un po' vecchia). Scheda nuova: si costruisce da un elenco di chiavi, le altre non arrivano alla pagina; lo script rifiuta chiavi doppie. |
| 15 | Media | Date nel futuro, «più vecchio», numeri grandi | **Accettato**: data al massimo domani; decide la data (≥ dell'incorporata), non il conteggio; `count` ≤ 10^10; dimensioni ≤ 2^40. |
| 16 | Media | Tetti per campo senza numeri | **Accettato**: tabella nella spec. |
| 17 | Media | Test sul globale `apps()` instabili | **Accettato**: si prova `merge` (puro); `install_remote` ha un solo test, in un binario a parte (`tests/it`). |
| 18 | Media | `local_api` legge il `curated.json` incorporato | **Accettato**: usa `snapshot_values()`. |
| 19 | Bassa | `numbers.js` gira prima di `cards.js` | **Accettato**: `cards.js` chiama `localizeCatalog` sui nodi nuovi. |
| 20 | Bassa | Preferiti: id sconosciuto scartato; tetto 16 KiB | **Accettato**: gli id validi ma sconosciuti si tengono, tetto 64 KiB. |
| 21 | Alta | Ridisegnare le 591 schede × 3 viste × 2 lingue senza il generatore Doop è troppo e fragile | **Accettato, cambia la strada («Veloce»)**: le schede nuove si disegnano dai dati in una forma sola; sulle schede già scritte si aggiornano sul posto solo i campi modificabili (testo, alternative, stelle, ultima uscita). Sparisce il confronto con le 591. Il «completo» (pagine senza schede scritte a mano, tutto dai dati) resta possibile dopo e richiede il generatore sul Mac di Pampa. **Da confermare con Pampa** («Veloce o completo?»): ho scelto il veloce perché soddisfa tutti i punti del «fatto quando» e il completo ne è un prolungamento, non uno spreco. |
| 22 | Media | La rete di sicurezza non gira in CI | **Accettato, con limite**: i test node non girano in CI (e non posso toccare i workflow: regola 17). Le regole di fusione stanno in Rust (girano); per la pagina: test node eseguiti da me e prova dal vivo, dichiarato nella PR. |
| 23 | Media | Script iniettato su 3 sistemi; tempo di disegno | **Accettato**: alla finestra va solo il sottoinsieme modificabile per le schede cambiate e le schede nuove complete; tempo misurato (tetto 300 ms). macOS e Windows **non provati** (scritto). |
| 24 | Bassa | JS scritto a mano | **Accettato**: dichiarato nella PR come deroga alla regola 11 (il frontend Tauri è già HTML/JS scritto a mano). |
| 25 | Bassa | Salvataggio in ritardo: corse | **Accettato**: scritto nella spec, con test. |

## Revisione del codice (fase 7)

Fatta da una sessione Claude nuova, sola lettura, con occhio di sicurezza, modello dichiarato **Claude Opus 5.5**
(autore: Claude Sonnet 5.5). Il testo integrale va nel commento della PR (rimandato: stop ai push ordinato dalla
regia). 12 punti, 3 da correggere prima dell'unione. Esito:

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 1 | Media | Il pulsante principale di una scheda nuova `self-hosted` apre `website` (`native.js`) | **Corretto**: `projectGuide`, `manualDownload` e «Apri nel browser» non usano `website` per le schede `remote`. |
| 2 | Media | `https://0xc0.168.1.0x1/` passa `link()` e il parser lo apre come `192.168.1.1` | **Corretto**: l'ultima etichetta dell'host deve cominciare con una lettera; test in `shift_cards` e in `catalog_links` contro il parser vero (`tauri::Url`). |
| 3 | Bassa-Media | Un id lunghissimo di una scheda scartata gonfia ogni aggiornamento e il log | **Corretto**: un id non valido si scrive «?». |
| 4 | Bassa-Media | Nomi con accenti e lettere simili (`Fırefox`, `L0calSend`) | **Corretto**: chiave del nome con NFKD, senza accenti e con le lettere simili e le cifre piegate. |
| 5 | Bassa | Id/nomi/repo di ricette non riservati (launcher, ricette senza scheda) | **Corretto**: riservati `LAUNCHER_ID`, nomi e repo delle ricette native. Resta: le app aggiunte dal catalogo ospitato a runtime (dopo `init`) non sono riservate; le installazioni le rifiuta comunque `Request::validate`. |
| 6 | Bassa | Conteggio senza data; campi aggiunti dove l'incorporata ha `null`; scheda fusa che non si legge come `App` | **Corretto**: la data è obbligatoria per sostituire, `alternatives` solo dove c'è già, la scheda fusa deve leggersi come `App`. |
| 7 | Bassa | `release.packages` può far comparire «Non supportata» | **Scritto** nei rischi (docs). |
| 8 | Bassa | Due avvii insieme possono far tornare indietro la copia | **Corretto**: file di blocco `shift-catalog-v2.lock` (chi lo trova non scrive e non aspetta; ripreso dopo 60 s se orfano) + test. |
| 9 | Bassa | Un errore di `localizeCatalog` lascia la scheda mezza dentro | **Corretto**: si localizza prima di mettere la scheda nella pagina. |
| 10 | Bassa | Un preferito di una scheda sparita non si toglie; file dei preferiti oltre il tetto | **Corretto**: un id sconosciuto si può togliere; `set` rifiuta una scrittura oltre 64 KiB. |
| 11 | Bassa | Solo 128 schede su 591 passerebbero come nuove | **Scritto** nei documenti (scelta consapevole: regole più strette per le schede nuove). |
| 12 | Bassa | `review.date`/`edition` e `download_size_checked` non controllati | **Corretto**: controllati. |
