#!/bin/bash

set -e

# if [ "$(hostnamectl hostname)" <> "server" ]; then
#     echo "This script must be run on the server"
#     exit 1
# fi

LINUX_TARGET_DIR="./linux-target"
WINDOWS_TARGET_DIR="./windows-target"

mkdir -p assets

rm -rf deploy_linux || true

export CARGO_TARGET_DIR="${LINUX_TARGET_DIR}"
mkdir deploy_linux
cargo build --release
cp "${LINUX_TARGET_DIR}/release/moba_try_7" deploy_linux
cp -r assets deploy_linux/

cd deploy_linux
tar -czvf linux.tar.gz *
mv linux.tar.gz ..
cd ..

rm -rf deploy_windows || true

mkdir deploy_windows
export CARGO_TARGET_DIR="${WINDOWS_TARGET_DIR}"
export CROSS_CONTAINER_ENGINE=podman
CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=rust-lld cross build --target x86_64-pc-windows-msvc --release
cp "${WINDOWS_TARGET_DIR}/x86_64-pc-windows-msvc/release/moba_try_7.exe" deploy_windows
cp -r assets deploy_windows

cd deploy_windows
7z a windows.7z *
mv windows.7z ..
cd ..
