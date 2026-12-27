#!/bin/sh
# Sur une extraction de travail uniquement, jamais dans le target du développeur.
set -eu
umask 077
cd "$(dirname "$0")/.."
essai=$(mktemp -d)
trap 'python3 -I -B -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$essai"' EXIT
mkdir "$essai/code"
git ls-files -z | tar -cf - --null -T - | tar -xf - -C "$essai/code"
ln -s "$PWD/node_modules" "$essai/code/node_modules"
cd "$essai/code"
cargo test --locked --offline -p cap-bureau --lib
cargo build --offline --locked --release --features admission --bin cap-pilote --target-dir "$PWD/target"
export CARGO_TARGET_DIR="$essai/ailleurs"
# Même avec le cache demandé et un pilote d'admission présent, l'archive
# doit être construite dans un répertoire neuf et ignorer la cible ambiante.
mkdir -p target/cap-dev
printf 'cache à ne pas utiliser' > target/cap-dev/cargo
printf 'cache à ne pas utiliser' > target/cap-dev/modules
CAP_CACHE_DEV=1 CAP_ARCHIVE="$essai/Cap.zip" sh mac/build.sh "$essai/Cap.app"
if cmp -s target/release/cap-pilote "$essai/Cap.app/Contents/MacOS/cap-pilote"; then
    echo "Ancien pilote livré" >&2
    exit 1
fi
test ! -e "$essai/Cap.app/Contents/MacOS/cap-suivi"
test -x "$essai/Cap.app/Contents/MacOS/cap-secours"
node tests/interface.cjs "$essai/Cap.app/Contents/Resources/index.html"
shasum -a 256 target/release/cap-pilote "$essai/Cap.app/Contents/MacOS/cap-pilote"
