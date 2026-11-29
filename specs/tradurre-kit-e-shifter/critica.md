# Critica del piano (fase 4)

Modello: Claude (sub-agent `codex-consultant`). Codex ha risposto «usage limit», quota esaurita
fino al 3 dic 2026, quindi la critica è di Claude e non ha un bias diverso dall'autore. La
revisione ufficiale resta quella di Claude in sessione nuova in sola lettura (eccezione di Pampa
del 23 nov).

| # | Gravità | Problema | Cosa si fa |
|---|---|---|---|
| 1 | High | Le righe `@plural` hanno un numero di forme diverso dall'inglese: confrontare la riga intera passa sempre per ja, zh, ru, uk, cs, pl, bs | Confronto forma per forma: ogni forma deve differire da entrambe le forme inglesi |
| 2 | High | «Diverso» si aggira con poco («Settings.») | Per ru, uk, ja, zh-CN, zh-TW, ka ogni riga fuori elenco deve contenere almeno una lettera della scrittura della lingua |
| 3 | Med | Le catture non coprono il tedesco (parole più lunghe) | Si aggiunge `de` a fr, ru, ja; il test controlla per tutte le lingue complete che Kit e SHIFTER stiano nella finestra |
| 4 | Med | Elenco eccezioni: chiave per (lingua, frase) copre anche il contesto `column` | Chiave (contesto, frase) e lingue; il test fallisce se una voce non corrisponde più a una riga uguale |
| 5 | Med | Confronto grezzo senza `unescape` | Si confronta dopo `catalog::unescape`, come il parser |
| 6 | Med | Regola 30 di AGENTS.md: un binario di test per crate | La prova dal vivo va in `tests/ui.rs`, nessun file nuovo in `tests/` |
| 7 | Med | Lingua per processo: assunzione non provata | `tests/ui.rs` già cambia `settings.language` in un solo processo (test kits en/it): provato con la cattura |
| 8 | Med | Regola 21: leggere anche l'albero di accessibilità con ogni cattura | `h.check_accessibility()` nel test, e screenshot letti |
| 9 | Low | `trim_end` del parser toglie gli spazi finali | Il test controlla che la traduzione non finisca con spazi |
| 10 | Low | Dove vanno le PNG | Fuori dal repo (cartella di lavoro), una scelta sui file da allegare alla PR |
| 11 | Med | Chi revisiona 2195 righe, e la stessa famiglia non dà indipendenza | Revisione ufficiale in sessione nuova (decisione di Pampa); il test garantisce «diverso e nella scrittura giusta», non «giusto»: lo scrivo nella PR |
