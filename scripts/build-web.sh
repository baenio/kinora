#!/usr/bin/env bash
# Build the Kinora browser app into apps/web/dist.
# Works on Linux and macOS, including Vercel's build image.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust not found; installing a minimal toolchain…"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

rustup target add wasm32-unknown-unknown >/dev/null

VERSION="$(sed -n '/name = "wasm-bindgen"/{n;s/version = "\(.*\)"/\1/p;q;}' Cargo.lock)"
if [ -z "$VERSION" ]; then
  echo "Could not determine the wasm-bindgen version from Cargo.lock" >&2
  exit 1
fi

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS-$ARCH" in
  Linux-x86_64) PLATFORM="x86_64-unknown-linux-musl" ;;
  Linux-aarch64) PLATFORM="aarch64-unknown-linux-gnu" ;;
  Darwin-x86_64) PLATFORM="x86_64-apple-darwin" ;;
  Darwin-arm64) PLATFORM="aarch64-apple-darwin" ;;
  *)
    echo "Unsupported platform $OS-$ARCH; install wasm-bindgen-cli $VERSION manually" >&2
    exit 1
    ;;
esac

TOOLS_DIR="target/tools"
BINDGEN="$TOOLS_DIR/wasm-bindgen-$VERSION-$PLATFORM/wasm-bindgen"
if [ ! -x "$BINDGEN" ]; then
  echo "Downloading wasm-bindgen $VERSION for $PLATFORM…"
  mkdir -p "$TOOLS_DIR"
  URL="https://github.com/rustwasm/wasm-bindgen/releases/download/$VERSION/wasm-bindgen-$VERSION-$PLATFORM.tar.gz"
  if ! curl -fsSL "$URL" | tar -xz -C "$TOOLS_DIR"; then
    echo "Prebuilt wasm-bindgen unavailable; building it with cargo (this takes a while)…" >&2
    cargo install wasm-bindgen-cli --version "$VERSION" --locked
    BINDGEN="$(command -v wasm-bindgen)"
  fi
fi

echo "Building kinora-web (release)…"
cargo build --release --target wasm32-unknown-unknown -p kinora-web

rm -rf apps/web/dist
mkdir -p apps/web/dist/pkg
echo "Running wasm-bindgen…"
"$BINDGEN" \
  --target web \
  --no-typescript \
  --out-dir apps/web/dist/pkg \
  --out-name kinora_web \
  target/wasm32-unknown-unknown/release/kinora_web.wasm

cp apps/web/index.html apps/web/dist/index.html
cp assets/brand/icon.png apps/web/dist/icon.png
cp assets/brand/favicon.ico apps/web/dist/favicon.ico
cp assets/brand/favicon-32x32.png apps/web/dist/favicon-32x32.png
cp assets/brand/apple-touch-icon.png apps/web/dist/apple-touch-icon.png
cp assets/brand/site.webmanifest apps/web/dist/site.webmanifest
cp assets/brand/android-chrome-192x192.png apps/web/dist/android-chrome-192x192.png
cp assets/brand/android-chrome-512x512.png apps/web/dist/android-chrome-512x512.png

echo "Browser build ready: apps/web/dist"
du -sh apps/web/dist 2>/dev/null || true
