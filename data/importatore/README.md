# Importazione dei candidati

Il giro usa gli indici pubblici e scrive i candidati per il controllo automatico (#576),
la verifica dei pacchetti (#577) e il generatore delle schede (#579).

```sh
python3 tools/app_nuove_trending.py importa --cache /percorso/cache-importatore --data 2026-12-13
```

Per riprendere, ripetere il comando con la stessa cache e la stessa data. La data
predefinita è quella UTC corrente. Ogni risposta completa viene salvata subito.
Un nuovo giorno usa una sottocartella distinta. A giro finito lo script stampa
il numero di righe lette, scritte e di dettagli HTTP 404 per fonte, oltre alle
richieste fatte e riusate. Se una fonte richiesta fallisce, il giro completo
termina con codice 1 e lascia i file del giro precedente. Usare directory di
uscita separate per giri in parallelo.

Per una verifica breve usare `--campione 1 --out /percorso/candidati-prova`.
Il campione legge una pagina per ricerca, fino a dieci dettagli per store e
OpenAlternative, e tutte le combinazioni previste di Trending. `--fonte` permette
di indicare una o più fonti per nome. Queste modalità scrivono anche i risultati
parziali in caso di errore e segnalano l'errore nel rapporto.

## Uscita

Un JSON per riga in `data/importatore/candidati/<fonte>.jsonl`. Il candidato
ha `fonte`, `id_fonte`, `repo`, `homepage`, `nome`, `licenza`, `stelle`,
`ultima_release` con `tag` e `data`, `pacchetti`, `testo_fonte` e
`licenza_metadati`. In `pacchetti` ogni voce ha `sistema`, `canale`, `url`,
`sha256`, `arch` e `scope`. Un valore sconosciuto è `null`, un testo assente
è `""`. Le date provengono dalla fonte. Per i canali store il tag può essere
la versione del pacchetto. Il controllo della release dell'autore spetta al
controllo automatico. Snap dichiara SHA3-384, distinto da SHA-256. Flathub
fornisce l'indirizzo del riferimento Flatpak. Il campo SHA-256 resta vuoto
finché il controllo dispone di una verifica.

La stessa app si unisce per repository GitHub o homepage, anche quando una
terza fonte fa da collegamento fra i due indirizzi. Le corrispondenze con
`curated.json` vengono escluse. Quando più fonti descrivono la stessa app, il
primo record nell'ordine degli adattatori fornisce `fonte`, `id_fonte` e
l'eventuale testo. I pacchetti distinti conservano il loro canale di origine.

## Fonti e licenze

| Fonte | Dati e attribuzione |
|---|---|
| ecosyste.ms Repos, Packages e Awesome | [Ecosyste.ms, CC BY-SA 4.0](https://ecosyste.ms/pricing.x). Si registrano i metadati strutturati con la fonte. L'elenco Repos legge fino a 100 pagine per giro. Projects espone i progetti delle liste Awesome. Packages pubblica gli indici Homebrew e Snap. Quando gli indici Flathub o winget risultano assenti, il rapporto lo segnala e si usano le fonti ufficiali. |
| Homebrew | [Homebrew Cask, BSD-2-Clause](https://github.com/Homebrew/homebrew-cask/blob/HEAD/LICENSE). Eventuale testo in `testo_fonte` dal campo `desc` del cask. |
| winget | [microsoft/winget-pkgs, MIT](https://github.com/microsoft/winget-pkgs/blob/HEAD/LICENSE). Eventuale testo in `testo_fonte` dal campo `ShortDescription` del manifest. |
| Flathub | [Licenza del singolo metainfo](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines/). L'API può omettere la licenza dei metadati. Il riuso del sommario richiede una licenza permissiva dichiarata esplicitamente nei metadati. |
| Snap Store | [Termini del servizio](https://ubuntu.com/legal/terms-and-policies/snap-store-terms). Si leggono le categorie pubbliche e le release stabili della traccia predefinita. Il testo dello store resta vuoto. |
| GitHub Search e Trending | [Termini GitHub](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service). Si importano gli identificativi e i metadati strutturati. Search divide la finestra di creazione per superare la soglia di 1.000 risultati per query, con oltre 1.000 stelle e push nei due anni precedenti. Trending legge giorno, settimana e mese nella pagina generale e per lingua. |
| GitTrend (`--fonte gittrend`) | Si controlla [robots.txt](https://gittrend.io/robots.txt) e si leggono fino a dieci identificativi unici `owner/repo` dall'ultima classifica pubblicata in [llms.txt](https://gittrend.io/llms.txt). La cache dell'elenco conserva solo gli identificativi. Se l'elenco non è accessibile o leggibile, lo script segnala il motivo e usa fino a dieci repository dalla pagina generale di GitHub Trending giornaliero. I [termini di GitTrend](https://gittrend.io/terms) dichiarano CC0 per le classifiche del sito. |
| OpenAlternative e Telegram | Il giro legge la sitemap delle schede e i tre archivi pubblici Telegram indicati in #575. Si usano i collegamenti ai progetti. La licenza per riusare i testi delle schede e dei messaggi non è accertata. |
