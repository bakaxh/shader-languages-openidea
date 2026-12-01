#!/usr/bin/env bash
set -euo pipefail

VERSION="2.0.0"
BASE="https://github.com/antaalt/shader-sense/releases/download/v$VERSION"
BIN_DIR="$HOME/.cargo/bin"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    ASSET="shader-language-server-x86_64-unknown-linux-gnu.zip"
    EXE="shader-language-server"
    ;;
  *)
    echo "No prebuilt binary for this platform. See $BASE" >&2
    exit 1
    ;;
esac

mkdir -p "$BIN_DIR"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading $ASSET ..."
curl -fL "$BASE/$ASSET" -o "$TMP/$ASSET"
unzip -q "$TMP/$ASSET" -d "$TMP/extract"

SRC="$(find "$TMP/extract" -type f -name "$EXE" -print -quit)"
if [ -z "$SRC" ]; then
  echo "$EXE not found in archive" >&2
  exit 1
fi

install -m 755 "$SRC" "$BIN_DIR/$EXE"
echo "Installed: $BIN_DIR/$EXE"
"$BIN_DIR/$EXE" --version
echo "Grant process:shader-language-server in OpenIDEA to start it."
