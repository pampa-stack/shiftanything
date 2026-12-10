# source this: environment of the guest folder (no sudo, no VM)
export OSP=${OSP:?cartella dell ospite}
export PATH=$OSP/root/usr/bin:$PATH LD_LIBRARY_PATH=$OSP/root/usr/lib/x86_64-linux-gnu
export NATIVE=${NATIVE:?eseguibile native-cycle}
