# Catture di Kit e SHIFTER tradotti (#67)

Fatte con il metodo kittest dei test di ui-egui, su vps-builder, finestra 1440 × 900, tema scuro:

```bash
ARTCRAFT_LAUNCHER_SNAPSHOTS=<cartella> cargo test -p artcraft-launcher-ui-egui --test ui \
  kits_and_shifter -- --test-threads=1
```

Il test salva le catture per tutte le lingue complete che si possono disegnare sulla macchina:
12 su 14. Giapponese e cinese tradizionale sono saltati su vps-builder perché manca un font di
sistema che il launcher riconosca; il cinese semplificato (WenQuanYi) copre la scrittura CJK.

| Lingua | Kit | SHIFTER |
|---|---|---|
| Francese (latina) | `kits-designer-fr.png` | `shifter-photoshop-fr.png` |
| Russo (cirillica) | `kits-designer-ru.png` | `shifter-photoshop-ru.png` |
| Cinese semplificato (CJK) | `kits-designer-zh-CN.png` | `shifter-photoshop-zh-CN.png` |

Resta in inglese ciò che non viene dai cataloghi: nomi dei ruoli (Designer, Architect…), fasi,
descrizioni delle app e nomi delle funzioni vengono dai dati dei kit e dei profili SHIFTER.
Le catture sono schermate della nostra app, senza materiale di terzi.
