# Prova dal vivo #517: MSI per utente e per macchina nella VM A (W7Std)

Punta `17c1461e` (harness `verify_windows_generic` cross-compilato per
`x86_64-pc-windows-gnu` dalla punta, SHA-256 `03963832…ad2c529c` verificato
nel guest prima di girare). Relay locale, ogni sessione sotto
`flock ~/lavori/vm-a.lock`; macchina `DESKTOP-36VK9R3`, utente `W7Std`
(non amministratore, scrittura su HKLM negata). Log in `log/`, script in
`log/f517-prova.ps1` e `log/f517-coda.ps1`; il giro buono è
`log/prova6-grave-rifiuti-proprieta-e-macchina.log`, gli altri restano per
confronto.

## Perimetro letto dal contenuto (identify, proprietà MSI)

| MSI | ALLUSERS | per macchina |
|---|---|---|
| Sniffnet 1.6.0 | `1` | sì |
| Deskflow 1.27.0 | `1` | sì |
| Netbird 0.85.0 | `1` | sì |
| Sunshine (build provata) | `1` | sì |
| Velociraptor 0.77.4 | `1` | sì |
| Navidrome 0.65.0 | `1` | sì |
| GanttProject 3.4.3400 | `1` | sì |
| GitHub Desktop 3.7.2 | `1` | sì |
| Ultimaker Cura 5.14.1 | `1` | sì |
| Vikunja Desktop 2.8.0 | assente | no |
| NormCap 0.6.0 (ricetta) | assente | no |
| Zulip 5.14.3 (ricetta) | assente | no |

9 MSI dei 10 dello studio sono inchiodati per macchina (`ALLUSERS=1`);
solo Vikunja promette per utente. NormCap e Zulip (ricette) promettono
per utente.

## Esito dal vivo (tutto come W7Std)

- Sniffnet: rifiutato con frase **prima di girare**
  («installs for the whole computer, even when started from your account…
  so it did not run it»), niente resta (`SNIFFNET_FOLDER_LEFT=False`,
  nessuno scarto macchina `SCOPE_MACHINE_NEW=0`).
- Vikunja: gira, poi è rifiutato con frase
  («installer wrote for the whole computer (the machine's list of
  programs: {DF7C1EEA…}), which the launcher does not do. Nothing was
  kept»), cartella sparita, nessuno scarto macchina o utente.
- NormCap: dopo il fix Copilot GRAVE (azione schedulata elevata letta
  dalle tabelle `CustomAction`/`InstallExecuteSequence`) rifiutato con
  frase **prima di girare** («did not run it»), niente resta.
- Zulip: solo identificato per utente (terzo install non provato,
  regola dei due tentativi).

**Nessun MSI si installa per utente come W7Std su questa VM**: anche i
pacchetti che promettono per utente registrano il prodotto nella lista
macchina, e il launcher li rifiuta e li toglie con frase, senza tenere
niente. I lotti recensiti giravano elevati (il per utente finiva
nell'account dell'amministratore, senza scarti macchina): ecco perché
lì passavano. Questo è un dato sui pacchetti, non un difetto del
percorso nuovo: i due strati di rifiuto (proprietà prima di girare,
macchina dopo aver girato con tolta) funzionano dal vivo, con frase,
senza finestre e senza UAC.

## Conseguenza per i conteggi

I 10 MSI restano offerti (`windows/x64 dopo 243 → 253`): il controllo
non scarica i pacchetti e non può leggere le proprietà. Dal vivo,
su questa VM, nessuno dei 10 si installa come utente standard: 9
rifiutati prima di girare, Vikunja dopo aver girato, sempre con frase
e senza tenere niente.

## Prova7: dopo la revisione Copilot 2 (punta `ab465485`)

Harness ricompilato dalla punta (SHA-256
`4f4ec40a…cd7ae773c`, verificato nel guest). Log in
`log/prova7-source-msi-2byte.log`, script in `log/f517-prova7.ps1`.
La nuova lettura (`Source=ALLUSERS` per il tipo 51, numeri a 2 byte)
conferma dal vivo gli stessi verdetti: Vikunja per utente alle
proprietà e rifiutato dopo aver girato, NormCap e Sniffnet per macchina
e rifiutati prima di girare, Zulip per utente solo identificato.
Niente resta, nessuno scarto macchina o utente.
