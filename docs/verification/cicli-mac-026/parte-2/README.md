# Cicli Mac 0.26 — parte 2

Prove successive alla [parte 1](../README.md), sul solo MacBook Air Apple
Silicon assegnato dal MAIN, da SSH, il 7 dicembre 2026. Nessuna immagine Mac,
nessun sorgente delle app terze letto. Ramo separato per lasciare ferma PR #306.

## Wasabi Wallet: versione e copia

Pacchetti ufficiali WalletWasabi/WalletWasabi:
[2.8.4](wasabi-v2.8.4-preflight.txt), [2.8.5](wasabi-v2.8.5-preflight.txt),
[byte e SHA-256](wasabi-wallet.tsv). Entrambi arm64, Developer ID
`L233B2JQ68`, notarizzati, nessuna chiave permesso rilevata.

[#314](https://github.com/pampa-stack/shiftanything/issues/314): entrambi i
campi versione di Info.plist dicono `2.8`. Il file **generato**
`Contents/MacOS/WalletWasabi.Fluent.Desktop.deps.json` dichiara invece il progetto
`WalletWasabi.Fluent.Desktop/2.8.4` oppure `/2.8.5`, tipo `project`.
La lettura è limitata alla precisa identità della scheda, a un file regolare
entro il bundle canonico e a 1 MiB. Richiede un unico progetto desktop stabile,
senza build metadata, della stessa famiglia major/minor. File assente,
ambiguo, esterno o incoerente non inventa il patch; altre app restano invariate.
[Test rosso](wasabi-red.txt), [verde](wasabi-green.txt), su fixture nostre.
Il primo controllo del digest nei record CodeResources non aveva stabilito
una corrispondenza per questo JSON. La [controprova successiva](wasabi-metadata-signature.txt)
sulla copia 2.8.4 con attributi dimostra invece `codesign --verify
--all-architectures --strict` verde sul JSON stesso, TeamIdentifier
`L233B2JQ68`, firma negli attributi `com.apple.cs.*`. Non è stata confusa
l'assenza del digest cercato con una prova di file non firmato. Il parser
legge la versione; l'autenticazione resta ai digest dei pacchetti revisionati
e alla verifica nativa completa del bundle copiato.

[#317](https://github.com/pampa-stack/shiftanything/issues/317): il
[primo tentativo](wasabi-before-copy-fix.txt) non arriva all'apertura.
Il preflight sul volume readonly passa, ma la copia senza attributi estesi
perde la firma di `System.Net.Security.dll`. La [controprova](wasabi-copy-proof.txt)
con `ditto --rsrc --extattr --noacl` torna verde per firma profonda e Gatekeeper.
La documentazione [Apple sui bundle e le firme negli attributi](https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/Procedures/Procedures.html)
spiega questo caso per eseguibili non Mach-O.

La correzione estende l'elenco già esistente ai soli bundle arm64 2.8.4/2.8.5,
con id, repository, bundle, nome e team attesi. La copia continua a escludere
ACL e continua a passare tutti i controlli rigorosi di firma, identità,
notarizzazione e policy prima della sostituzione. I test rifiutano altre
identità, nomi, team e versioni, compresa 2.8.6.

È stata valutata anche la copia con attributi per tutte le app. I controlli
rigorosi continuerebbero a verificare il codice, ma `--extattr` conserva anche
metadati diversi dalle firme; la prova di questa coppia non dimostra l'esito
del primo avvio per tutte le ricette e i loro attributi di provenienza.
L'elenco è quindi una scelta di perimetro verificato, **non** una prova che la
copia generale sia insicura. Una politica generale merita una modifica
separata con prove su bundle ordinari e bundle con firme negli attributi.

[Ciclo dopo la correzione](wasabi-air-cycle.txt), completato sull’Air:
installa 2.8.4 → normale controllo propone 2.8.5 → aggiorna → apre la finestra
iniziale Wasabi Wallet, letta attraverso AX → arresta i processi → rimuove.
Il motore rileva 2.8.4 e 2.8.5 anche se Info.plist resta 2.8. Nessuna creazione
di portafogli, nessuna transazione e nessuna interazione con Get Started.
Quattro controlli TCC preflight silenziosi, nessun prompt registrato e nessuna
finestra degli agenti di sistema. Preferenze personali del portachiavi
invariate, sentinella intatta, Cestino privato, profilo eliminato e nessun nuovo
nome esterno rilevato. Restano i limiti del controllo sui soli nomi e del
profilo non sandbox descritti nella parte 1. **178 → 179 Mac** per questo lotto.

## Altre esclusioni

[MeshLab 2023.12](meshlab-2023.12-preflight.txt), precedente stabile della
2025.07, contiene solo x86_64. Nessuna apertura; non è una coppia arm64 per il
ciclo richiesto. Non attribuiamo firma o permessi oltre il punto in cui il
filtro architettura si è fermato.

[LazPaint 7.3](lazpaint-v7.3-preflight.txt): solo x86_64, filtro fermato prima
di firma e permessi. [OpenOrienteering Mapper 0.9.6](mapper-v0.9.6-preflight.txt)
e [wxMaxima 26.12.0](wxmaxima-26.12-preflight.txt): immagini con Software
License Agreement, non montate. Nessuna interazione con licenze o sistema.
Le pagine release/expanded_assets di jamovi v2.7.30/v2.7.16/v2.7.12 non
espongono pacchetti Mac; una distribuzione esterna richiede una ricetta e prove
proprie e non viene contata. La ricerca riguarda i candidati del catalogo,
le due riserve documentate nella parte 1 e queste sei ricerche aggiuntive;
non pretende di dimostrare l'assenza di ogni altra distribuzione compatibile.

## Verifica finale

Origin/main `ab9dc0cd` unito nel ramo parte 2, catalogo rigenerato edizione20.
`release-notes.py HEAD`8f43296e conta **179 Mac,317 Linux,91 Windows**,618 schede.
Fmt, clippy core/native tutti i target, suite core/native --no-fail-fast,
Python48, Node11 e controlli catalogo/funzioni ripetuti dopo l'unione: verdi.
Helper Keychain9 verdi nella prova precedente. Ignorati preesistenti invariati;
nessuna prova della suite GUI/wasm dichiarata. [Dettaglio](verifiche.txt).
