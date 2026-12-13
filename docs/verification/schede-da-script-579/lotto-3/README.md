# Terzo lotto di schede installabili

Il lotto aggiunge 97 schede con Installa su Linux x64 o Windows x64. L’obiettivo era 250. L’inventario dei 749 candidati Linux e Windows residui della [#583](https://github.com/pampa-stack/shiftanything/pull/583) proviene dalla selezione della [#627](https://github.com/pampa-stack/shiftanything/pull/627), che aveva già sottratto i progetti a catalogo prima del secondo lotto, quelli con esito solo su altri sistemi e l’app differita.

| Primo motivo di esclusione | Candidati |
| --- | ---: |
| Già entrati nel catalogo | 250 |
| Pacchetto senza ricetta compatibile o verifica sufficiente | 185 |
| Licenza della release senza riscontro al tag | 117 |
| Riservati ai lotti [winget #628](https://github.com/pampa-stack/shiftanything/pull/628) e [Flathub #630](https://github.com/pampa-stack/shiftanything/pull/630) | 74 |
| Documentazione al tag senza riscontro | 5 |

Gli [scarti](scarti.json) conteggiano un solo motivo per candidato. La deduplica usa gli URL di progetto e sito dei cataloghi sulla base `4bcbb1c0` e alle revisioni `623f53ca` di winget e `7fbc99b2` di Flathub. Restano attivi il filtro GitHub e le esclusioni AppStream del lotto 2. Sono stati esclusi anche i candidati che richiedono una verifica sui contenuti per adulti o sulle condizioni d’uso.

Tre licenze sono state confermate da AppStream per lo stesso repository e lo stesso tag. La generazione riusa `schede_importate.py` per tassonomia, testi bilingui e confronto anticopia. Per gli archivi Linux, il lettore esistente verifica hash e dimensione e individua l’eseguibile senza avviarlo. I programmi con finestra ammessi riusano la ricetta esistente degli archivi portabili. Su Windows si riusa la ricetta MSI esistente anche quando la lettura delle proprietà del pacchetto ha attestato l’ambito macchina. Il lotto riusa la logica di aggiornamento della #627 che preserva le impostazioni locali. La verifica del lotto è statica.

Il [campione di 20 schede](campione.json) è scelto per hash dell’ID. Per ciascuna scheda sono stati confrontati release, URL, dimensione e SHA-256 con la release GitHub ufficiale. Sono stati riletti anche il riferimento editoriale e la licenza al tag. Il [rapporto](evidence.json) registra gli esiti promossi e i [controlli agente](controlli-agente.json) indicano la documentazione consultata. I fatti da Homebrew Cask conservano la [licenza già registrata nel primo lotto](../LICENSE.homebrew-cask).

## Rigenerazione

Dalla radice del repository, con `jsonschema`, un checkout della base e l’accesso a GitHub:

```sh
lotto=docs/verification/schede-da-script-579/lotto-3
work=$(mktemp -d)
git worktree add --detach "$work/base" 4bcbb1c0
python3 "$lotto/../lotto-2/confronti.py" "$lotto/candidati.json" "$work/confronti.json"
python3 tools/schede_installabili.py "$lotto/candidati.json" \
  --controls "$lotto/controlli-agente.json" --redazione "$lotto/redazione.json" \
  --confronti "$work/confronti.json" --baseline "$work/base" \
  --limit 250 --out "$work/generati"
cmp "$work/generati/evidence.json" "$lotto/evidence.json"
cmp "$work/generati/curated.json" crates/core/curated.json
cmp "$work/generati/auto-checked-platforms.json" apps/shiftanything-tauri-proof/auto-checked-platforms.json
```
