# Canali per le schede senza pacchetto

Misura del 12 dicembre 2026 su `origin/main` (`fc0c2d0a`) e sugli esiti del controllo automatico dello stesso giorno. Il denominatore include le schede che lo standard ferma perché manca un pacchetto per il sistema e il chip.

| Sistema | Schede misurate | Nuove con Installa | Candidati solo con #537 | Senza un canale idoneo |
|---|---:|---:|---:|---:|
| Mac arm64 | 199 | 0 | 1 | 198 |
| Linux x64 | 195 | 0 | 0 | 195 |
| Windows x64 | 220 | 0 | 0 | 220 |

Tutte le schede hanno un esito. Nessuna nuova voce passa la regola stretta, quindi il catalogo conserva i dati di partenza. Il candidato per la regola larga è [Langflow](https://formulae.brew.sh/api/cask/langflow.json). Il cask offre 1.13.1 e la release dell'autore è 1.14.0. L'hash della variante arm64 coincide con quello della [lettura Air del 10 dicembre](https://github.com/pampa-stack/shiftanything/commit/f7aeadc66fb5d4eb7ead0bac56be75f81f10b64a). Su Linux, l'AppStream conferma il repo di Jellyfin, che resta escluso per la decisione sui server della [#519](https://github.com/pampa-stack/shiftanything/pull/519).

## Ripetere la misura

```bash
mkdir -p /tmp/shift-canali
python3 tools/canali_catalogo.py --cache /tmp/shift-canali --report /tmp/shift-canali/esiti.json
```

Il JSON elenca ogni scheda e le fonti valutate. Le risposte mancanti e i pacchetti Mac in attesa di lettura statica hanno esiti propri. `--apply` scrive le sole nuove voci che passano e offrono il tasto. `--mac` prende le letture statiche già disponibili per hash.

Homebrew usa i cask attivi e le loro varianti. Winget cerca gli alias della scheda nell'indice e verifica il manifest dell'ultima versione indicizzata. Un pacchetto winget pubblicato con un nome del tutto diverso resta fuori dalla ricerca; per i file sul sito dell'autore serve anche il collegamento al repo nel manifest locale en-US. Su Linux, lo scanner incrocia l'intero AppStream x86_64 con il repo della scheda e richiede la conferma dell'API Flathub prima di usare il ref stabile OSTree. I test usano manifest e AppStream sintetici originali, inclusi nel file di test con la licenza del progetto.
