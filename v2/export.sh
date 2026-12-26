#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

NAME="Bo"
PROGRAM="bo"
ICON="eyes"
MACOS="13.0"
NEUTRAL_FOLDER="/private/tmp/$PROGRAM"
DESTINATION="${1:-/Applications}"
APP="$NEUTRAL_FOLDER/$NAME.app"

copy_to_neutral_folder() {
  mkdir -p "$NEUTRAL_FOLDER"
  rsync -a --delete --exclude /target --exclude /.git --exclude "/$NAME.app" ./ "$NEUTRAL_FOLDER/"
}

build_program() {
  (
    cd "$NEUTRAL_FOLDER"
    export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
    export CFLAGS="-ffile-prefix-map=$HOME=/build"
    cargo build --release --locked --jobs "${JOBS:-3}"
  )
}

write_info() {
  local version
  version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
  cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleExecutable</key><string>$PROGRAM</string>
  <key>CFBundleIdentifier</key><string>dev.$PROGRAM.app</string>
  <key>CFBundleIconFile</key><string>$ICON</string>
  <key>CFBundleIconName</key><string>$ICON</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>$MACOS</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
PLIST
}

assemble_app() {
  rm -rf "$APP"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$NEUTRAL_FOLDER/target/release/$PROGRAM" "$APP/Contents/MacOS/"
  cp -R assets/film "$APP/Contents/Resources/"
  cp assets/icons/LICENSE "$APP/Contents/Resources/pierre-icons-license.txt"
  write_info
  xcrun actool "assets/$ICON.icon" --compile "$APP/Contents/Resources" --app-icon "$ICON" \
    --platform macosx --minimum-deployment-target "$MACOS" --target-device mac \
    --output-partial-info-plist /dev/null > /dev/null
  codesign --force --sign - "$APP"
}

check_for_private_paths() {
  if grep -rqaF "$HOME" "$APP"; then
    echo "The app contains paths from $HOME" >&2
    exit 1
  fi
}

copy_to_neutral_folder
build_program
assemble_app
check_for_private_paths
ditto "$APP" "$DESTINATION/$NAME.app"
echo "$DESTINATION/$NAME.app"
