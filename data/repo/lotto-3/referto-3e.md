# Lotto 3e del catalogo Repo (500 schede)

Parte del lotto 3 (+3.000 schede in sei lotti da 500, dopo `main` e lotto 2).
Metodo, filtri (adulti e strumenti dannosi), regole di classificazione, misura a
5.999 schede e comando di riproduzione: [PR #642](https://github.com/pampa-stack/shiftanything/pull/642)
(`data/repo/lotto-3/README.md`). Questo lotto segue il lotto 3a nello stesso ordine di
utilità e stelle: schede da 1048 a 1662 stelle.

- Categorie principali: sistema 301, video 85, design 57, foto 33, voce 18.
- Rigenerato dopo le revisioni del MAIN con il filtro «strumenti dannosi» e le regole di
  categoria più strette (#642): le schede del primo giro sono in parte sostituite.
  `tools/correggi_schede_repo.py` su questo lotto corregge 0 schede.
- Nessuna sovrapposizione con le schede di `main`, del lotto 2, degli altri lotti 3 e dei
  repo comparsi nelle PR aperte #617, #618, #630, #631, #634, #639.
- Campione di 20 (SHA-256 dell'URL) confrontato con l'API REST di GitHub e con lo
  standard sui tre sistemi: **20 su 20 coerenti**, nessuna installabile
  (`installabile: false`; un file senza hash pubblicato non rende mai installabile
  una scheda), [campione](campione-3e.jsonl).
- Limite noto: classificazione automatica; alcune schede hanno una categoria o una frase
  più generica del dovuto.
