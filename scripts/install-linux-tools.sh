#!/bin/sh
# Debian 12 amd64 build host / Debian 12 amd64 构建机
set -eu
sudo -n dpkg --add-architecture arm64
sudo -n apt-get update
sudo -n apt-get install -y --no-install-recommends squashfs-tools qemu-user gcc-aarch64-linux-gnu libc6-dev-arm64-cross libstd-rust-dev:arm64
