#!/bin/sh
# From the repository root, on Apple Silicon with Xcode 26 or later.
set -eu
umask 077
test "$(uname -s)-$(uname -m)" = Darwin-arm64
cmp mac/CAP.icon/Assets/Seuil.svg ui/signes/CAP-Seuil.svg
mkdir -p target
build=$(mktemp -d "$PWD/target/demo-mac.XXXXXXXX")
app="$build/CAP Demo.app"
res="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$res" "$build/icons"
xcrun actool "$PWD/mac/CAP.icon" --compile "$build/icons" --app-icon CAP \
    --enable-on-demand-resources NO --minimum-deployment-target 15.0 \
    --platform macosx --target-device mac --output-partial-info-plist "$build/icon.plist"
cp "$build/icons/CAP.icns" "$res/"
cp demo/Essayer-CAP.html demo/Try-CAP.html "$res/"
cp LICENSE.md LICENSE.en.md CHANGELOG.md CHANGELOG.en.md mac/DEMO.md \
    THIRD_PARTY_NOTICES.md THIRD_PARTY_NOTICES.en.md "$res/"
xcrun swiftc -parse-as-library -O -target arm64-apple-macosx15.0 \
    -file-prefix-map "$PWD"=/CAP mac/Demo.swift -o "$app/Contents/MacOS/CAPDemo"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>CAP Demo</string>
  <key>CFBundleDisplayName</key><string>CAP Demo</string>
  <key>CFBundleExecutable</key><string>CAPDemo</string>
  <key>CFBundleIconFile</key><string>CAP.icns</string>
  <key>CFBundleIdentifier</key><string>io.github.michaelpierrot.cap.demo</string>
  <key>CFBundleVersion</key><string>24</string>
  <key>CFBundleShortVersionString</key><string>0.3.4</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array><string>fr</string><string>en</string></array>
  <key>LSMinimumSystemVersion</key><string>15.0</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
chmod 755 "$app" "$app/Contents" "$app/Contents/MacOS" "$res" "$app/Contents/MacOS/CAPDemo"
chmod 644 "$app/Contents/Info.plist" "$res"/*
codesign --sign - --options runtime "$app"
codesign --verify --deep --strict "$app"
zip="$build/CAP-Demo-0.3.4-macOS-arm64.zip"
ditto -c -k --norsrc --keepParent "$app" "$zip"
ditto -x -k "$zip" "$build/check"
codesign --verify --deep --strict "$build/check/CAP Demo.app"
diff -qr "$app" "$build/check/CAP Demo.app"
shasum -a 256 "$zip"
