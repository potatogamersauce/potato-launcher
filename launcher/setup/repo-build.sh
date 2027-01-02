#!/bin/bash
# build.sh engine | native | launcher     (see README.md for what is needed)
# The installer is put together from finished builds by launcher/setup/pack.sh.
set -e; cd "$(dirname "$0")"; export MSYS2_ARG_CONV_EXCL='*'; mkdir -p out
# No path of this PC in the programs.
h="$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")"; u="$(cygpath -w "${RUSTUP_HOME:-$HOME/.rustup}")"
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$h=cargo"$'\x1f'"--remap-path-prefix=$u=rustup"$'\x1f'"--remap-path-prefix=$(cygpath -w "$PWD")=potato"
engine() { (cd engine; cargo build --release --locked -p larp); }
native() { (cd engine/native; cargo build --release --locked -p potato-game --lib; cargo build --release --locked -p potato-game --bin potato-native; cd pack; cargo build --release --locked); }
launcher() { bash launcher/build.sh "$PWD/out/Potato.exe" winexe; }
case "$1" in engine|native|launcher) "$1";; *) echo "build.sh engine | native | launcher"; exit 1;; esac
