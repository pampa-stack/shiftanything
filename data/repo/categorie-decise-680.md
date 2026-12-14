# Categorie e pubblico decisi da un modello (#680)

Il 14 dicembre 2026 un modello ha deciso, una volta per repo, categoria e pubblico delle schede Repo. Il risultato è in
[categorie-decise.tsv](categorie-decise.tsv) e vale prima delle regole sulle parole.

## Cosa è stato fatto

- **Repo decisi**: 4.540 su 4.571. Gli altri 31 non si decidono: 27 hanno l'avviso «da usare solo su sistemi e reti tuoi o con
  autorizzazione» (lo conservano) e 4 sono esclusi da [strumenti-esclusi.tsv](strumenti-esclusi.tsv). **Non decisi per errore: 0.**
- **Modello**: GLM Flash del piano a canone (`glm-5.3-flash`, ragionamento spento, temperatura 0), lotti di 25 repo, 183 lotti.
- **Token**: 920.470 su 3.000.000 (include la prova da 20 repo). Nessun repo ha avuto bisogno della seconda richiesta.
- **Cambi**: 1.902 schede su 4.540 cambiano categoria rispetto alle regole (42 %): 172 vanno in `giochi`, 109 in `casa`, 5 in `eventi`.
- **Testi**: il modello sceglie solo chiavi da un elenco chiuso; le frasi sono quelle di
  `tools/categorie_repo.tsv` e `tools/pubblici_repo.tsv`. Quando la categoria non cambia, la scheda tiene la sua frase.
- **Feed**: `catalogo_repo.py` sulle schede di main esce 0: 4.567 voci, 2.985.270 byte, SHA-256
  `a448da1b924e0c7de8a5eaf72c219142bcd07f7f28238792b06743c5f7e7b828`.

## Misura: l'obiettivo «meno di 2 su 100» NON è raggiunto

200 schede a caso (seme `6802`, pescate da `random.Random(seme).sample` sui repo decisi ordinati per nome in minuscolo, esclusi i 46
repo che ho visto mentre scrivevo prompt e categorie: la lista dei casi della PR 685). Il giudice è **Codex (famiglia OpenAI)**,
non Qwen: il credito OpenRouter era finito (errore 402), Gemini e Copilot non sono autenticati su VPS1 e l'AX42 non è raggiungibile
da qui. I giudizi, con il motivo di ognuno, sono in [misura-categorie-680.tsv](misura-categorie-680.tsv).

| Giudizio | Schede |
|---|---|
| giusta (categoria e pubblico) | 177 |
| sbagliata (almeno una delle due) | 22 (11 %) |
| dubbia | 1 |

Di queste 22: **categoria sbagliata 11** (5,5 %), **pubblico sbagliato 15**, entrambe 4. Il pubblico sbaglia più della categoria perché
l'elenco chiuso non ha una frase vicina per temi, driver, editor e altri casi stretti («desktop» scelto per un tema di Vim).
Il giudice è severo sul pubblico e lo stesso modello che ha deciso ha un solo passaggio; non ho ritoccato prompt o elenchi dopo la
misura, perché il campione ora è visto. **Non propongo la pubblicazione** del feed Repo con questi dati.

## Controlli della issue 680 e della PR 685

Su 44 repo dei casi presenti, 41 hanno una categoria accettabile. Le 3 che non lo sono: `Kosinkadink/ComfyUI-AnimateDiff-Evolved` (foto, doveva
essere video), `Munter/subfont` (design, doveva essere sviluppo), `Klipper3d/klipper` (design, doveva essere sistema: la definizione di
«design» che ho dato al modello nomina la stampa 3D). Test: `tools/tests/test_categorie_decise.py`.

## Cosa serve per arrivare a meno di 2 su 100

1. Più frasi di pubblico per temi, driver, editor, firmware, e una scelta «generico» quando nessuna calza.
2. Togliere «stampa 3D» dalla definizione di `design`.
3. Rifare i lotti con un modello più forte sulle schede in cui la categoria è incerta, e misurare su un campione nuovo (altro seme).
4. Le categorie `giochi`, `casa`, `eventi` non hanno ancora l'etichetta nel launcher (`crates/ui-egui/src/curated.rs`, più le righe i18n).
