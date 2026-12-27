#!/usr/bin/env bash
# Run from an amd64 Linux host. / 在 amd64 Linux 构建机上运行。
set -euo pipefail
cd "$(dirname "$0")/.."
arch=${1:-}
runner=()
case "$arch" in
  amd64)
    cpu=x86_64
    digest=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    ;;
  arm64)
    cpu=aarch64
    digest=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
    runner=(qemu-aarch64)
    ;;
  *) echo "Usage / 用法  bash scripts/package-linux.sh amd64|arm64" >&2; exit 2 ;;
esac
target="$cpu-unknown-linux-gnu"
RUSTFLAGS='-C target-feature=+crt-static' cargo build --locked --release --target "$target" --target-dir target
bin="$PWD/target/$target/release/fcheck"
if readelf -l "$bin" | grep 'INTERP'; then
  echo "Expected a static binary / 需要静态链接程序" >&2
  exit 1
fi
version=$("${runner[@]}" "$bin" version)
version=${version#fcheck }
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
mkdir -p dist/linux target/appimage
out="$PWD/dist/linux"
work=$(mktemp -d "$PWD/target/appimage/$arch.XXXXXXXX")
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$work"' EXIT
export TMPDIR="$work"

# Debian package / Debian 安装包
deb="fcheck_${version}_${arch}.deb"
mkdir -p "$work/pkg/DEBIAN"
install -Dm644 LICENSE "$work/pkg/usr/share/doc/fcheck/copyright"
install -Dm755 "$bin" "$work/pkg/usr/bin/fcheck"
cat > "$work/pkg/DEBIAN/control" <<CONTROL
Package: fcheck
Version: $version
Architecture: $arch
Section: science
Priority: optional
Maintainer: fcheck contributors <fcheck@users.noreply.github.com>
Description: Offline checker for engineering derivations in Markdown
 Checks dimensions, algebra, branches and symbolic sums using exact arithmetic.
CONTROL
dpkg-deb --root-owner-group --build "$work/pkg" "$work/$deb"
test "$(dpkg-deb -f "$work/$deb" Architecture)" = "$arch"
dpkg-deb -x "$work/$deb" "$work/deb"

# Type 2 AppImage. Verify the pinned runtime before using it.
# 固定运行时版本，校验通过后才可用于组装和测试。
runtime="$PWD/target/appimage/runtime-$cpu"
if [[ ! -f $runtime ]]; then
  curl -fsSL --retry 2 --max-time 120 \
    "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$cpu" \
    -o "$work/runtime"
  echo "$digest  $work/runtime" | sha256sum -c -
  mv "$work/runtime" "$runtime"
fi
echo "$digest  $runtime" | sha256sum -c -
app="fcheck-$version-$arch.AppImage"
dir="$work/fcheck.AppDir"
install -Dm755 "$bin" "$dir/usr/bin/fcheck"
install -Dm644 LICENSE "$dir/usr/share/doc/fcheck/copyright"
ln -s usr/bin/fcheck "$dir/AppRun"
cat > "$dir/fcheck.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=fcheck
Comment=Check engineering derivations
Comment[zh_CN]=核验工程公式推导
Exec=fcheck --help
Icon=fcheck
Terminal=true
Categories=Science;Math;
DESKTOP
cat > "$dir/fcheck.svg" <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">
  <rect width="64" height="64" rx="12" fill="#16415d"/>
  <path d="M12 33l13 13 27-30" stroke="#7cebc9" stroke-width="7" fill="none"/>
</svg>
SVG
ln -s fcheck.svg "$dir/.DirIcon"
mksquashfs "$dir" "$work/fs" -all-root -noappend -comp gzip -processors 2 -quiet -no-progress
cat "$runtime" "$work/fs" > "$work/$app"
chmod 755 "$work/$app"

# Exercise both package payloads without root or FUSE. / 无需 root 或 FUSE。
(cd "$work" && "${runner[@]}" "./$app" --appimage-extract >/dev/null)
for root in "$work/deb" "$work/squashfs-root"; do
  cmp LICENSE "$root/usr/share/doc/fcheck/copyright"
done
for exe in "$work/deb/usr/bin/fcheck" "$work/squashfs-root/AppRun"; do
  cmp "$bin" "$exe"
  test "$("${runner[@]}" "$exe" --version)" = "fcheck $version"
  "${runner[@]}" "$exe" --help > "$work/help"
  grep -q -- '--conditions' "$work/help"
  "${runner[@]}" "$exe" check examples/mixed/proof.md --json > "$work/report.json"
  python3 -c 'import json,sys; sys.exit(json.load(sys.stdin)["status"] != "VERIFIED")' < "$work/report.json"
done
if [[ $arch == amd64 ]]; then
  test "$("$work/$app" --appimage-extract-and-run --version)" = "fcheck $version"
fi
mv "$work/$app" "$work/$deb" "$out/"
echo "Verified / 已核验  $app  $deb"
