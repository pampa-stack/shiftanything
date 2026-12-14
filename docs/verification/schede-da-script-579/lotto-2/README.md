# Secondo lotto di schede installabili

Il lotto parte dalla [misura finale della #583](https://github.com/pampa-stack/shiftanything/pull/583) e dal catalogo di `26680fd7`. Dei 1.138 candidati sopra lo standard, 212 corrispondevano già al catalogo, 176 avevano un esito positivo solo su altri sistemi e uno era differito. Per 749 candidati restava almeno un esito positivo su Linux x64 o Windows x64. La #583 aveva già applicato le esclusioni per adulti da descrizione, topic o flag GitHub. Durante la selezione sono stati ricontrollati descrizioni e topic GitHub e le classificazioni AppStream disponibili.

Il [materiale di ingresso](candidati.json) conserva i dati degli asset, i riscontri di licenza ai tag e le impronte dei riferimenti editoriali. Le [descrizioni bilingui](redazione.json) sono originali e il controllo anticopia è quello di `schede_importate.py`. I [controlli agente](controlli-agente.json) citano la documentazione consultata. Un esito `none` indica che la fonte consultata non documentava un accesso per pilotare l'app. Il [rapporto](evidence.json) registra le schede promosse con la fonte del download pubblico. Gli [scarti](scarti.json) hanno un solo motivo per identità. Il [campione](campione.json) è ordinato per hash dell'ID e collega documentazione, release e licenza.

Il prezzo verificato riguarda l'edizione pubblicata come download gratuito. Account, servizi esterni e hardware citati nelle schede possono avere condizioni proprie. Per AppImage la lettura ha verificato la risposta HTTP e la dimensione, usando il digest pubblicato da GitHub. Su Windows sono stati ricalcolati gli hash dei pacchetti e verificati il tipo dei setup, l'eseguibile avviabile negli ZIP o l'ambito utente negli MSI. La selezione cercava una piattaforma per candidato, dando precedenza ad AppImage. I pacchetti sono stati esaminati senza eseguirli.

I fatti sui cask provengono da [Homebrew Cask](https://formulae.brew.sh/api/cask.json) sotto la [licenza già registrata nel primo lotto](../LICENSE.homebrew-cask). I file di verifica conservano URL, hash e metadati fattuali del referto, senza allegare pacchetti, icone, README o altri materiali dei progetti. Per la parte Flathub sono stati consultati l'indice dell'importatore e le schede AppStream dei progetti.

## Riproduzione

Dalla radice del repository, con `jsonschema`, un checkout della base e l'accesso a GitHub per rileggere i confronti:

```sh
lotto=docs/verification/schede-da-script-579/lotto-2
work=$(mktemp -d)
git worktree add --detach "$work/base" 26680fd7
python3 "$lotto/confronti.py" "$lotto/candidati.json" "$work/confronti.json"
python3 tools/schede_installabili.py "$lotto/candidati.json" \
  --controls "$lotto/controlli-agente.json" --redazione "$lotto/redazione.json" \
  --confronti "$work/confronti.json" --baseline "$work/base" \
  --limit 250 --out "$work/generati"
cmp "$work/generati/evidence.json" "$lotto/evidence.json"
cmp "$work/generati/curated.json" crates/core/curated.json
cmp "$work/generati/auto-checked-platforms.json" apps/shiftanything-tauri-proof/auto-checked-platforms.json
```

`confronti.py` interrompe la riproduzione se una fonte ufficiale è cambiata rispetto alle impronte registrate il 13 dicembre 2026.
