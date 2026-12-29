# CAP 0.3.1 b19 · Local reading from the Dock

[Français](DOCK.md)

This historical macOS build for Apple silicon opens only the current read-only collection. The installed product and other builds keep their entry points. Keep the workspace, data hashes and collection outside the repository.

## Preparation

In a private area of the account, create a UTF-8 JSON file no larger than 4,096 bytes with exactly three fields. Use `base` for the path relative to the canonical home directory, ending in `courant.sqlite`, `donnees` for its SHA-256 hash and `annexes` for the SHA-256 hash of the neighbouring `courant.annexes` file. Use lowercase hexadecimal. Use a closed generation with no other writer, trusted directories and direct paths without symlinks.

Export `CAP_DOCK_REPERE` (JSON path relative to home) and `CAP_DOCK_EMPREINTE` (SHA-256 of its exact bytes) for this build only. With neither variable present, ordinary arguments remain available. Incomplete configuration or extra arguments with an active marker prevent opening. The reader also checks both content hashes. A new generation or location requires a newly validated build.

## Isolated build

From the repository root with local Rust tools and Xcode, use a fresh, private, unsynced folder for `build`. This example assumes both marker variables are set.

```sh
set -eu
umask 077
: "${build:?}" "${CAP_DOCK_REPERE:?}" "${CAP_DOCK_EMPREINTE:?}"
mkdir "$build/sortie"
CARGO_BUILD_JOBS=4 RUSTFLAGS="--remap-path-prefix=$HOME=/local" \
  cargo build --offline --locked --target-dir "$build/cible" -p cap-bureau \
  --features hote-mac,essai-echanges --release --bin cap-bureau
xcrun actool "$PWD/mac/CAP.icon" --compile "$build/sortie" --app-icon CAP \
  --enable-on-demand-resources NO --minimum-deployment-target 15.0 \
  --platform macosx --target-device mac --output-partial-info-plist "$build/actifs.plist"
```

The source symbol is an exact copy of `ui/signes/CAP-Seuil.svg`. Verify with `cmp`. Keep both icon compiler outputs, `Assets.car` and `CAP.icns`. Prepare a separate `CAP.app` with the single executable `cap-bureau` at `Contents/MacOS/CAP`. Put both icons and the verified b18 `index.html` in `Contents/Resources`. Start from the b18 manifest. Set the identifier to `local.cap.lecture.dock03`, build to 19 and minimum to 15.0. Use `CAP` for name, display name, executable, icon name and icon file. The principal class is `NSApplication`.

Sign the new package locally with `codesign --sign -`, then check with `codesign --verify --deep --strict`. Repeat verification after copying and after extracting the archive. Local signing does not certify the publisher. An app-only archive restores no personal data.

## Acceptance and rollback

Check argument rejection, current reading, conversation counts, search and navigation around a passage. Compare database and attachment hashes before and after. Keep archives separate. To go back, quit this app and reopen the previous launcher. No data migration is needed.
