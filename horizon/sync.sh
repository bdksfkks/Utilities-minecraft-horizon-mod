#!/bin/sh
# Copia el código común de ../src (Starling) a src/ (Horizon), menos lib.rs y compat.rs,
# que son propios de cada motor.
set -e
cd "$(dirname "$0")"
for f in ../src/*.rs; do
    name=$(basename "$f")
    case "$name" in lib.rs|compat.rs) continue ;; esac
    sed 's/mod_api::sunrise_part/mod_api::horizon_part/' "$f" > "src/$name"
done
echo "Código común copiado a horizon/src"
