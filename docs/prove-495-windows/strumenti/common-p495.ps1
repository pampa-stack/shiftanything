# Prologo dei job #495: namespace tutto mio (utente P495Std, cartella C:\sq\p495), così nessun altro lavoro nella VM mi tocca i file né io i suoi.
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
$W='C:\sq\p495'; $L=''
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='launcherII'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\p495\w7common.ps1')))
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\p495\uia.ps1')))
$W='C:\sq\p495'
$StdUser='P495Std'; $StdHome="C:\Users\$StdUser"; $StdRoaming="$StdHome\AppData\Roaming"; $StdLocal="$StdHome\AppData\Local"; $L="$StdLocal\ShiftAnything"
