# Revisioni indipendenti, ramo f/prove-shifter-85 (#85)

Revisori: Claude, sessioni nuove, sola lettura (eccezione di Pampa del 23 nov), una per revisione, senza il mio giudizio nel brief: solo il codice, i dati e il compito. Data 2026-11-29. Le pagine le hanno riscaricate loro (curl, il downloader dello script, WebFetch). I campioni sono in `campioni-revisione.json` (profilo, app, funzione, stato), estratti con un seme fisso. Le tre sessioni hanno controllato **104 righe** sulle pagine vive (40 + 29 + 35), più di 5 volte il minimo di 20 chiesto dal mandato.

## Revisione 1 — 40 righe (14 supported, 10 partial, 3 unsupported, 13 non trovata), stato prima del terzo lettore

**Verdetto: gravi sì, in una sola area (prove positive non pertinenti).** Frasi alla lettera: tutte e 270 le frasi positive sono nella pagina viva (202 pagine riscaricate, 0 illeggibili). **3 su 40 non reggono (7,5 %)**:

| Riga | Esito | Motivo |
|---|---|---|
| sublime-text / geany / indicizzazione-simboli (partial) | non regge | la frase parla di indicizzazione dei file di progetto, non di simboli: è passata perché contiene «indexing» |
| okta / authentik-community / sso (supported) | non regge | la frase non nomina authentik né dice che l'app fa SSO |
| indesign / scribus / text-styles (unverified) | non regge | la pagina che lo dice era di terzi (`caewa/scribus-mcp`), non ufficiale |

6 righe «regge con riserva» (nota che aggiunge qualcosa, frase vaga, pagina letta solo in parte). Rilievi sul codice: **Media** (6): il controllo «la frase nomina la funzione» usa radici di 5 lettere come sottostringa; l'accordo tra due lettori Claude condivide lo stesso errore; la nota delle «non trovata» afferma più di quanto il lettore ha visto; `note_it`/`note_en` sono testo libero mai confrontato con la pagina; la negazione di `unsupported` è larga; `dominio_base` con `.co.uk`; regola di forge diverse da GitHub. **Bassa** (5): pagine di agenti di terzi tra le «ufficiali», DNS rebinding e testo nascosto (della #97), cache che memorizza anche gli errori, test che non coprono l'iniezione, numeri della spec.

**Cosa ho fatto:** pagine degli agenti `official: false` escluse (142 righe «non trovata» ripulite); parola della funzione a inizio parola; `dominio_base` con suffissi a due livelli; proprietario solo sulla forge della repo; un **terzo lettore** severo (Sonnet 5.5) ha riletto tutte le 270 prove concordate vedendo solo definizione e frase: **15 ritirate** (tra queste le due righe sbagliate sopra), **63 note** del modello sostituite dalla frase della pagina; test nuovi.

## Revisione 2 — 29 righe nuove (12 supported, 8 partial, 9 non trovata, di cui 3 ritirate), dopo il terzo lettore

**Nessun falso `supported`: 0 su 20 prove positive e le 3 ritirate sono giuste.** 3 su 29 non reggono (10,3 %), tutte «non trovata» sbagliate (VLC `playback`, ONLYOFFICE `animations`, Orca Slicer `multi-extruder`): la pagina giusta era tra quelle lette. Erano tutte celle dove un lettore aveva proposto una prova e l'altro no. Rilievi sul codice: **Media-Alta**: le pagine di terzi rientravano dai dati (una «non trovata» scritta in una scheda diventa «pagina già citata»); `--sostituisci` troppo largo; il proprietario di una repo GitLab valeva anche su GitHub. **Bassa**: suffissi a due livelli incompleti, 44 prove positive senza definizione del produttore per il terzo lettore, note imprecise («frames»/«drawings»), log in append, numeri della spec.

**Cosa ho fatto:** le fonti delle «non trovata» non tornano più come pagine citate, `--sostituisci` vale solo per ritirare la stessa prova di questo lavoro (con test), il proprietario vale solo sulla forge della repo, più suffissi; il terzo lettore ha riletto le **99 proposte rimaste senza accordo** (frase nella pagina, parola della funzione, almeno 5 parole): **74 confermate**.

## Revisione 3 — 35 righe (25 delle 74 proposte confermate, 10 non trovata), stato finale

**Nessuna frase assente o inventata.** Conteggio severo: **7 su 35 (20 %)**; solo errori netti: 1 (la riga VLC `screen-recording` / quicktime-player, supported: la frase descrive un'opzione da riga di comando, non la registrazione dello schermo, e la riga è stata ritirata). Per classe: supported 1/14, partial 4/11 (la frase non dimostra il limite: `partial` sottodichiarato, la funzione c'è), non trovata 2/10 deboli (EspoCRM `record-views-filters`, AnythingLLM `progetti`: nelle pagine lette c'era una frase che bastava per un `partial`). Il revisore nota che le prove recuperate dal terzo lettore sono per il 53 % `partial` contro il 14 % di quelle concordate e hanno frasi più generiche (voci di elenco, un quickstart): le tengo dichiarate come meno forti (`read_by` = `proposta-di-un-lettore+verifica`).

## Limiti rimasti (dichiarati nella PR)

- «Non trovata» può essere un falso: nei campioni 2 su 10 (revisione 3) e 3 su 9 (revisione 2) delle non trovata non ritirate avevano una frase utile; la copertura mostrata è quindi una stima per difetto.
- Tutti i lettori sono Claude (Haiku, Sonnet): Codex senza quota fino al 3 dicembre, nessuna revisione di un'altra famiglia.
- Il revisore 3 non ha potuto aprire i blob GitHub (503/400 dal suo IP) e ha usato i file raw.
