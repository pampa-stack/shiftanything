# Prove che non sono andate a buon fine

Le scrivo perché dicono cose vere sul motore.

**Prova 1 (16:10).** Motore di upstream, repo da GitHub, `qwen3:1.7b`. Fallisce in 2 secondi: «Ollama model 'nomic-embed-text' not found». Il controllo confronta il nome con `nomic-embed-text:latest`, quello che Ollama elenca (`api/rag/rag.py:50`). Cura: nome con `:latest` nella configurazione (rischio 4 della spec).

**Prova 1b (16:12-16:27).** Stesso motore e configurazione corretta. Indicizzazione riuscita (12 documenti, 168 pezzi, 2 min). Poi il modello da 1,4 GB è rimasto 12 minuti 40 secondi in «loading model tensors» (carico della macchina 19-22); Ollama ha scritto «Load failed … timed out waiting for llama-server» e il motore ha segnato il compito `failed` con «No valid <wiki_structure> XML found in response». Tre prove dirette a Ollama subito dopo (contesto 4096, 16000, 32000) hanno caricato il modello in 2,3-5,4 s: non riprodotto. Lo script di misura è caduto con un timeout di 60 s sulla richiesta di stato (corretto: ora tollera i timeout e registra la risposta di `/health`).

**Prova 2 (16:29-16:44), interrotta da me.** Configurazione di upstream (`top_k` 20, contesto 32000), 8 thread di Ollama sotto il tetto di 2 CPU. Indicizzazione: 2 min 28 s (168 pezzi, ~0,9 s l'uno). Chiamata di struttura: lettura di un prompt di ~13.700 token in circa 590 s (23 token/s di media, 40 all'inizio), poi scrittura a **0,76 token/s**. A 130 token scritti, dopo 13 minuti, l'ho interrotta: una pagina da 1.500 token ne avrebbe chiesti 33 solo di scrittura. Non è un risultato del motore ma di thread e tetto: vedi la prova 3.
