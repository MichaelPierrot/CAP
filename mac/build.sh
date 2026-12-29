#!/bin/sh
set -eu
umask 077
test "$(uname -m)" = arm64 || { echo "Construction réservée à un Mac Apple Silicon en mode natif" >&2; exit 1; }
cd "$(dirname "$0")/.."
dest=${1:-"$PWD/dist/Cap.app"}
case "$dest" in */Cap.app) ;; *) echo "Dossier Cap.app attendu" >&2; exit 1 ;; esac
if test -e "$dest" || test -L "$dest"; then echo "Destination existante, choisir un dossier neuf" >&2; exit 1; fi
resultat="$dest"
etape="$(mktemp -d)"
# Nettoyage limité au répertoire privé créé par cette invocation.
trap 'python3 -I -B -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$etape"' EXIT
dest="$etape/Cap.app"
version=$(cargo metadata --offline --locked --no-deps --format-version 1 | node -p "JSON.parse(require('fs').readFileSync(0,'utf8')).packages.find(p=>p.name==='cap').version")
test -x node_modules/.bin/tsc || { echo "Compilateur local absent, voir le guide" >&2; exit 1; }
node_modules/.bin/tsc --project tsconfig.json --outDir "$etape/ui"
node --check "$etape/ui/ui/app.js"
node --check "$etape/ui/bureau/hote.js"
# Réemploi explicite en développement uniquement. Une archive repart toujours à neuf.
sortie="$etape/cargo"
# Les chemins de la chaîne Rust ne doivent pas identifier le compte local.
if test "${CAP_ECHANGES:-0}" = 1; then
    export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/local"
fi
if test "${CAP_CACHE_DEV:-0}" = 1 && test -z "${CAP_ARCHIVE:-}"; then
    sortie="$PWD/target/cap-dev/cargo"
fi
cargo build --target-dir "$sortie" --offline --locked --no-default-features --features sqlite-integree --release --bin cap-pilote --bin cap-relais --bin cap-arret --bin cap-secours
mkdir -p "$dest/Contents/MacOS" "$dest/Contents/Resources"
liens=$(otool -L "$sortie/release/cap-arret")
if printf '%s\n' "$liens" | grep -iq sqlite; then
    echo "Dépendance SQLite interdite pour l'arrêt" >&2
    exit 1
fi
options=hote-mac
identifiant=local.cap.demo.bureau.b24
if test "${CAP_ECHANGES:-0}" = 1; then
    options=hote-mac,essai-echanges
    identifiant=local.cap.demo.echanges.b24
fi
cargo build --target-dir "$sortie" --offline --locked --release -p cap-bureau --features "$options" --bin cap-bureau
cp "$sortie/release/cap-bureau" "$dest/Contents/MacOS/Cap"
for f in cap-pilote cap-relais cap-arret cap-secours; do
    cp "$sortie/release/$f" "$dest/Contents/MacOS/$f"
done
node ui/assembler.mjs "$dest/Contents/Resources/index.html" "$etape/ui" "$etape/ui/bureau/hote.js" "$version"
cat > "$dest/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Cap</string>
<key>CFBundleDisplayName</key><string>Cap</string>
<key>CFBundleIdentifier</key><string>$identifiant</string>
<key>CFBundleExecutable</key><string>Cap</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>24</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$dest/Contents/Info.plist"
for f in "$dest"/Contents/MacOS/*; do
    test "$(lipo -archs "$f")" = arm64 || { echo "Binaire incompatible avec ce lot" >&2; exit 1; }
done
codesign --force --sign - "$dest"
codesign --verify --deep --strict "$dest"
for f in cap-pilote cap-relais cap-arret cap-secours; do
    cmp "$sortie/release/$f" "$dest/Contents/MacOS/$f"
done
mkdir -p "$(dirname "$resultat")"
if test -n "${CAP_ARCHIVE:-}"; then
    test ! -e "$CAP_ARCHIVE" && test ! -L "$CAP_ARCHIVE" || exit 1
    ditto -c -k --norsrc --keepParent "$dest" "$CAP_ARCHIVE"
    ditto -x -k "$CAP_ARCHIVE" "$etape/controle"
    codesign --verify --deep --strict "$etape/controle/Cap.app"
    diff -qr "$dest" "$etape/controle/Cap.app"
fi
ditto "$dest" "$resultat"
codesign --verify --deep --strict "$resultat"
diff -qr "$dest" "$resultat"
