#!/bin/bash

set -e

# if [ "$(hostnamectl hostname)" <> "server" ]; then
#     echo "This script must be run on the server"
#     exit 1
# fi

TARGET_DIR=$(cargo metadata --format-version 1 --no-deps | jq .target_directory -r)

rm -r deploy_linux || true

mkdir deploy_linux
bevy build --release
cp "${TARGET_DIR}/release/moba_try_7" deploy_linux
cp -r assets deploy_linux/

rm -r deploy_windows || true

mkdir deploy_windows
CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=rust-lld cross build --target x86_64-pc-windows-msvc --release
cp "${TARGET_DIR}/x86_64-pc-windows-msvc/release/moba_try_7.exe" deploy_windows
cp -r assets deploy_windows

