# Cicli Windows A per la 0.26: terzo lotto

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
