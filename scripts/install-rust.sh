#!/bin/sh
set -eu
sudo -n apt-get update
sudo -n apt-get install -y cargo rustc rustfmt librust-regex-dev librust-num-rational-dev librust-serde-json-dev
# Debian 离线源码目录中部分校验值缺失，使用项目锁文件中的 crates.io 校验值。
mkdir -p .cargo-local/registry
python3 - <<'PY'
from pathlib import Path
import re, json, shutil
for name, ver, checksum in re.findall(r'name = "(.*?)"\nversion = "(.*?)"\nsource = ".*?"\nchecksum = "(.*?)"',Path("Cargo.lock").read_text()):
    src = Path("/usr/share/cargo/registry") / f"{name}-{ver}"
    dst = Path(".cargo-local/registry") / src.name
    if checksum.startswith("Could"):
        raise ValueError(name)
    if not dst.exists():
        shutil.copytree(src, dst)
    manifest = dst / ".cargo-checksum.json"
    data = json.loads(manifest.read_text())
    if data["package"] == "Could not get crate checksum":
        data["package"] = checksum
        manifest.write_text(json.dumps(data))
PY
cat > .cargo-local/config.toml <<EOF2
[source.crates-io]
replace-with = "local"
[source.local]
directory = "$PWD/.cargo-local/registry"
EOF2
echo '在项目根目录执行 export CARGO_HOME="$PWD/.cargo-local"'
