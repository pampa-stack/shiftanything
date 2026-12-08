# Cicli Windows A per la 0.26: terzo lotto

> **Aggiornamento (#363):** questi quattro cicli provavano la conservazione dei dati solo con un marker sintetico e giravano su codice precedente alla punta. Sono rifatti con dati scritti dall'app stessa sul codice di `main` in [cicli-windows-363](../cicli-windows-363/README.md). Esito: Material Maker, Godot e Kopia restano verificate; **Cutter torna non verificata per Windows** (la 2.4.1 non ha digest pubblicato). Il testo qui sotto resta come registro di allora.

## Material Maker: ciclo completato

Su Windows 11 x64 nella VM AX42, il backend ha installato lo ZIP [1.7](https://github.com/RodZill4/material-maker/releases/tag/1.7), aperto l'editor, aggiornato allo ZIP [1.8](https://github.com/RodZill4/material-maker/releases/tag/1.8), riaperto l'editor e disinstallato l'app. Le due finestre sono state lette: [prima](material-maker/open-old.png) · [dopo](material-maker/open-new.png) · [log](material-maker/cycle.log). L'editor mostrava circa 3 FPS; non è stato salvato alcun progetto.

Gli archivi misurano 109.821.136 e 109.622.143 byte; SHA-256 rispettivamente `deb4416bc939861d48097a866a8b2bf0363c29ff64874f2e04478658ff900808` e `4dc604a09b8f2143f429aaba42e0829a83137c4e8b0d91b79d610c542c5ee9ff`, coerenti tra pagina pubblica, host e VM. La ricetta accetta solo queste due ricevute e il binario previsto. Le versioni del binario terminano in `.0`; non si scartano altri valori.

Un marker sintetico **separato** dai dati dell'app è stato creato prima dell'installazione: SHA-256 prima e dopo `72c8618ff1d8e3afec4aa4c4298c62d7289dc06b57c8ac089e10e13cc0164370`. La cartella indicata da `APPDATA` isolato non mostrava il profilo atteso nella sonda: questo marker non prova la conservazione del profilo reale o di un progetto. Dopo la disinstallazione non restano l'eseguibile, processi della prova né voci di disinstallazione; restano le sole cartelle vuote `doc/_sources` ([#354](https://github.com/pampa-stack/shiftanything/issues/354)).

Il verificatore è stato adattato con [questa patch](strumenti/material-maker-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1). Gli script registrano installazione, aggiornamento e disinstallazione; i metadati delle due release sono nella cartella `strumenti`. Il verificatore Windows è stato compilato dallo snapshot `de310a53` con la ricetta Material Maker in preparazione. Il test Windows della struttura ZIP è passato. Le catture delle sole finestre sono state lette.

## Godot Engine: ciclo completato

Su Windows 11 x64 nella VM AX42, il backend ha installato lo ZIP standard x64 [4.7.1](https://github.com/godotengine/godot-builds/releases/tag/4.7.1-stable), aperto il gestore progetti, aggiornato allo ZIP [4.7.2](https://github.com/godotengine/godot-builds/releases/tag/4.7.2-stable), riaperto il gestore e disinstallato l'app. [Prima](godot/open-old.png) · [Dopo](godot/open-new.png) · [Log](godot/cycle.log). Le finestre sono state ridimensionate per stare sullo schermo e lette; non è stato creato alcun progetto. Per la prova si è isolato `APPDATA`.

Gli archivi misurano 84.198.557 e 86.013.866 byte; SHA-256 rispettivamente `c7a289051eaefb460b0106b60e9cd5bee0ef55fd102dcb2bed1eb356cf3d90a1` e `731980f9608d61333e5baf54a2ef17210acc7a538446c0cb9969f002aca1e953`, coerenti tra pagine ufficiali, host e VM. Sono ammesse solo queste due ricevute e i rispettivi editor, non gli eseguibili console. Il `ProductVersion` usa la forma `4.7.x.stable.official`.

Il marker sintetico **separato** dai dati di Godot è stato creato prima dell'installazione: SHA-256 prima e dopo `72c8618ff1d8e3afec4aa4c4298c62d7289dc06b57c8ac089e10e13cc0164370`. Non dimostra la conservazione di un progetto o del profilo reale. Dopo la disinstallazione non rimangono cartella del programma, processi della prova né voci di disinstallazione; il profilo isolato resta per ispezione.

Il verificatore è stato adattato con [questa patch](strumenti/godot-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1). Gli script nella stessa cartella riportano il ciclo; i metadati riproducono le due release. La build Windows usava lo snapshot `33c30b3f` con la ricetta Godot in preparazione; il test Windows della selezione dell'editor è passato.

## Cutter: ciclo completato

Su Windows 11 x64 nella VM AX42, il backend ha installato lo ZIP [2.4.1](https://github.com/rizinorg/cutter/releases/tag/v2.4.1), aperto la finestra “Open File”, aggiornato allo ZIP [2.5.0](https://github.com/rizinorg/cutter/releases/tag/v2.5.0), riaperto la finestra e disinstallato l'app. [Prima](cutter/open-old.png) · [Dopo](cutter/open-new.png) · [Log](cutter/cycle.log). Non è stato aperto alcun file. Una sonda separata della 2.5.0 ha mostrato la finestra di benvenuto con la versione; le catture del ciclo sono state lette.

Gli archivi misurano 142.553.852 e 140.530.846 byte; SHA-256 rispettivamente `7156882b79870355f25fb273f36a313b71e0e76cd97e5a5765db4d163da39175` e `a04154a03a392dbf5886a629938582f7d23a93636fa0611c3e1c34905b197e69`. I digest coincidono tra host e VM; la pagina 2.5.0 pubblica lo stesso digest, quella 2.4.1 non lo esponeva. Sono ammessi solo questi due archivi. I due eseguibili non espongono ProductVersion: la versione rilevata dopo l'installazione proviene dalla ricevuta del launcher, legata allo ZIP verificato. L'eccezione vale solo in assenza della versione e con la ricevuta esatta; una versione presente ma diversa è rifiutata.

Il marker sintetico **separato** dai dati di Cutter ha SHA-256 prima e dopo `72c8618ff1d8e3afec4aa4c4298c62d7289dc06b57c8ac089e10e13cc0164370`; non dimostra la conservazione di un progetto o del profilo reale. Dopo la disinstallazione non rimangono eseguibile, processi della prova né voci di disinstallazione, ma restano le sole cartelle vuote `lib/cmake/rz_bp`, riconducibili allo stesso residuo della [#354](https://github.com/pampa-stack/shiftanything/issues/354). Il profilo `APPDATA` isolato resta per ispezione.

Il verificatore è stato adattato con [questa patch](strumenti/cutter-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1); gli script e i metadati delle release sono nella stessa cartella. La build Windows usava lo snapshot `6f284fe2` con la ricetta Cutter in preparazione; il test della ricevuta in assenza di versione è passato su Windows.

## Kopia: ciclo completato

Su Windows 11 x64 nella VM AX42, il backend ha installato lo ZIP KopiaUI [0.23.0](https://github.com/kopia/kopia/releases/tag/v0.23.0), aperto la schermata di scelta del tipo di archivio, aggiornato allo ZIP [0.23.1](https://github.com/kopia/kopia/releases/tag/v0.23.1), riaperto la schermata e disinstallato l'app. [Prima](kopia/open-old.png) · [Dopo](kopia/open-new.png) · [Log](kopia/cycle.log). Non sono stati creati o collegati repository né usate credenziali; le catture sono state lette. `APPDATA` e `LOCALAPPDATA` erano isolati e il verificatore usava una copia portatile con dati del launcher separati.

Gli archivi misurano 154.549.140 e 156.437.031 byte; SHA-256 rispettivamente `748e9135e5ac1c5b485b6078914347bab442532798adba6638495af9895bf99a` e `66e1075a036e1b2446269c2a0d4d852e791a6ca0753d348cb85889f07ee04602`, coerenti tra pagine ufficiali, host e VM. I due eseguibili sono PE x86-64; sono ammessi solo questi archivi e solo l'interfaccia `KopiaUI.exe` alla radice. I ProductVersion terminano in `.0`, verificato senza scartare altre revisioni.

Il marker sintetico **separato** dai dati di Kopia ha SHA-256 prima e dopo `72c8618ff1d8e3afec4aa4c4298c62d7289dc06b57c8ac089e10e13cc0164370`; non dimostra la conservazione di un repository o del profilo reale. Dopo la disinstallazione non rimangono la cartella del programma, processi della prova né voci di disinstallazione; profili e cartella del verificatore portatile restano per ispezione.

Il verificatore è stato adattato con [questa patch](strumenti/kopia-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1); gli script e i metadati delle release sono nella stessa cartella. La build Windows usava lo snapshot `0f7b91a5` con la ricetta Kopia in preparazione. Il primo test Windows ha individuato che il nome generico `kopia.exe` era ammesso: dopo la correzione, il test della scelta esclusiva di `KopiaUI.exe` è passato.
