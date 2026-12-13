# Secondo lotto AppImageHub: 275 schede con Installa su Linux x64

Seguito di [appimagehub-1](../appimagehub-1/README.md), che spiega fonte, regole, controllo agente e limiti: valgono tutti anche qui.
Il lotto parte dai 283 candidati pronti che restavano dopo il primo (il feed è lo stesso del 13 dicembre 2026) e dal catalogo con il
primo lotto già dentro (base `550baa37`, branch `pampa-stack/shift-corsia-linux`). I testi sono scritti da sotto-agenti Sonnet del piano a
quota solo per le 247 voci che non li avevano; le altre 36 usano i testi già scritti per il primo lotto.

| `install_key_counts` | Prima (con il lotto 1) | Dopo |
| --- | ---: | ---: |
| Linux x64 | 1.268 | 1.543 |
| Mac con chip Apple | 240 | 240 |
| Windows x64 | 564 | 564 |
| Schede uniche con Installa | 1.503 | 1.778 |

Rispetto a main (`62f58f7d`) Linux x64 passa da 768 a 1.543 (+775 con i due lotti) e le schede da 1.570 a 2.345.

## Esito

283 candidati → 275 schede. Le 8 voci che non entrano:

- `hashcat-reactor`, `paint-software`, `nowcaption`, `openuml`, `osuradio`, `beamdeck`, `files-fm-sync`: il testo è stato rifiutato dal controllo anticopia
  (frasi o sequenze di tre parole uguali a feed, descrizione GitHub o README).
- `qtrfpowermeter`: il testo passa, ma il pacchetto non ha superato la ricetta di main (nessun pacchetto nel formato supportato verificato).

Il generatore ha aggiunto una regola dopo il primo lotto: nessun nome di sito per adulti (`F95Zone`, `LewdCorner`, `Nutaku`) nelle descrizioni.

## Verifiche

- Campione di 20 confrontato con la fonte ufficiale con `campione.py` (voce del feed, release per tag, dimensione e digest dalla REST API,
  file di licenza al tag, licenza SPDX del repository, risposta HTTP del file): 20/20.
- Riproduzione byte per byte di `curated.json` e `auto-checked-platforms.json` da `candidati.json`, `redazione.json` e `controlli-agente.json`
  con la base `550baa37` (`confronti.py` conferma README e descrizione GitHub fissati al commit citato):

```sh
lotto=docs/verification/schede-da-script-579/appimagehub-2
work=$(mktemp -d)
git worktree add --detach "$work/base" 550baa37
python3 "$lotto/confronti.py" "$lotto/candidati.json" "$work/confronti.json"
python3 tools/schede_installabili.py "$lotto/candidati.json" \
  --controls "$lotto/controlli-agente.json" --redazione "$lotto/redazione.json" \
  --confronti "$work/confronti.json" --baseline "$work/base" --out "$work/generati"
cmp "$work/generati/evidence.json" "$lotto/evidence.json"
cmp "$work/generati/curated.json" crates/core/curated.json
cmp "$work/generati/auto-checked-platforms.json" apps/shiftanything-tauri-proof/auto-checked-platforms.json
```

## Il tetto delle schede

Con 2.345 schede il v2 pesa circa 3,47 MB su 4 MiB: restano circa 480 schede prima del tetto di dimensione, e il tetto delle schede
(2.500, portato lì nel primo lotto) lascia 155 posti. Il prossimo lotto oltre questi numeri richiede il formato `-v3` o un altro modo
di spezzare il file.
