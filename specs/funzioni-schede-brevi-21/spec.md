# Funzioni con fonte per le schede brevi di SHIFTER (#21)

Partenza (commit 6b726dad, ramo base `f/pro-371-next-verification`): 103 profili SHIFTER, 208 funzioni,
274 coppie profilo+app, 456 evidenze. **76 profili hanno meno di 3 funzioni** (72 con una sola, 4 con due),
80 funzioni in tutto, 149 coppie. Il commento del 28 nov dice «54 su 77» fonti generiche; una scansione
grezza dei percorsi (`overview`, `/product/`) ne trova solo 14, quindi la regola nuova è più severa:
la fonte deve essere la pagina che parla di quella funzione, non quella del prodotto.

## Cosa si consegna

1. **Parte A.** Ognuno dei 76 profili corti arriva a 3-4 funzioni in totale. Ogni funzione (anche quella
   già presente) ha una pagina ufficiale del produttore (aiuto, documentazione, note di rilascio) letta il
   29 nov 2026, con la data nel campo `checked` della funzione in `crates/core/funzioni.json`.
2. **Parte B.** I 15 prodotti più nominati dalle schede che non hanno un profilo (quelli nominati da 5 app o
   più: Conductor, Cursor, ChatGPT, LM Studio, Sublime Text, QuickTime Player, Adobe Acrobat Reader,
   HubSpot CRM, NotebookLM, Obsidian, Okta, OpenVPN Connect, Snagit, Tailscale, TextSniper) ricevono un
   profilo con 3-4 funzioni e fonti. Le app che li nominano in `alternatives` entrano da sole (regola #15):
   sono le coppie guadagnate. Gli altri 379 prodotti senza profilo restano fuori da questo lavoro e
   restano elencati da `funzioni_catalogo.py senza-profilo`.
3. I tre file letti dal programma si rigenerano con `python3 tools/funzioni_catalogo.py genera`, mai a mano.
4. Nessuna evidenza inventata: per le funzioni nuove ogni alternativa resta «non verificato», tranne le
   alternative a **Cursor, ChatGPT e LM Studio** (aggiunta in corso d'opera, scoperto che il comando di SH*FTER
   scarta le app senza copertura: senza evidenze i nuovi abbinamenti non si vedono e la prova dal vivo sarebbe
   vuota). Per queste 3 schede ogni evidenza `supported` o `partial` ha la pagina ufficiale dell'app e la frase
   letta (`evidenze.json`); dove la prova manca, nessuna riga. Le fasi del Kit che usano un profilo
   diventato multi-funzione dicono quali funzioni sono della fase (`steps[].phase`): le stesse di oggi, così
   il Kit non cambia (nessuna alternativa «confermata» nasce senza fonte).

## Criteri di finito

1. Test Rust (`funzioni.rs`) e test Python: nessun profilo con meno di 3 funzioni; ogni funzione ha
   fonte `https://`, data `checked` valida e non futura, e pagina diversa dalle altre funzioni dello stesso profilo (stessa pagina = stesso host senza `www.`, stesso percorso senza `/` finale, query e frammento ignorati; fa eccezione `#page=N` dentro un PDF).
2. `funzioni_catalogo.py verifica` verde; test Rust che ricalcola i file verde; tutti i test di
   `tools/tests` e di core verdi; `cargo fmt` e clippy `-D warnings` verdi.
3. Il Kit non cambia (167 opzioni prima e dopo) e nessuna evidenza esistente cambia (le 456 di prima restano; ne arrivano 62 per Cursor, ChatGPT e LM Studio, 518 in tutto):
   confronto con `funzioni_catalogo.py confronta 6b726dad`.
4. Per ogni funzione, `docs/verification/funzioni-schede-brevi-21/fonti.json` conserva pagina, frase
   letta alla lettera, versione e data; uno script (`tools/verifica_fonti_funzioni.py`) riscarica la pagina
   e controlla che la frase ci sia; le pagine che lo script non può leggere (JavaScript, blocchi) sono
   elencate a parte, non contate come lette dallo script.
5. Catture lette (PNG aperti) di SHIFTER in IT e EN su 3 prodotti nuovi, prima e dopo.
6. Revisione di Claude in sessione nuova, sola lettura, che ricontrolla a campione almeno 15 fonti, incollata
   come commento nella PR.

## Fuori scopo

`agent` e `release` delle schede (la PR #76 li tocca); evidenze delle alternative per le funzioni nuove, tranne le 3 schede sopra (le altre 73 coppie nuove e le funzioni nuove dei 76 profili arricchiti: ticket a parte);
i 379 prodotti senza profilo non nominati da 5 app o più.
