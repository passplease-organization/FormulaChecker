#!/bin/sh
set -eu
sudo -n apt-get update
sudo -n apt-get install -y cargo rustc rustfmt curl
if [ "${1:-}" = "--windows" ]; then
    sudo -n apt-get install -y libstd-rust-dev-windows gcc-mingw-w64-x86-64-posix
fi
# Debian 12 的旧版 Cargo 不支持稀疏索引，直接按锁文件校验下载的依赖。
mkdir -p .cargo-local/vendor
python3 - <<'PY'
from pathlib import Path
import re, json, subprocess, hashlib
for name, ver, checksum in re.findall(r'name = "(.*?)"\nversion = "(.*?)"\nsource = ".*?"\nchecksum = "(.*?)"',Path("Cargo.lock").read_text()):
    root = Path(".cargo-local/vendor")
    dst = root / f"{name}-{ver}"
    if (dst / ".cargo-checksum.json").exists():
        continue
    for url in (f"https://rsproxy.cn/api/v1/crates/{name}/{ver}/download",f"https://static.crates.io/crates/{name}/{name}-{ver}.crate"):
        proc = subprocess.run(["curl","-fsSL","--max-time","30",url],stdout=subprocess.PIPE)
        if proc.returncode == 0 and hashlib.sha256(proc.stdout).hexdigest() == checksum:
            break
    else:
        raise ValueError(f"依赖下载或校验失败 {name}")
    subprocess.run(["tar","-xzf","-","-C",root],input=proc.stdout,check=True)
    (dst / ".cargo-checksum.json").write_text(json.dumps(dict(package=checksum,files={})))
PY
cat > .cargo-local/config.toml <<EOF2
[source.crates-io]
replace-with = "local"
[source.local]
directory = "$PWD/.cargo-local/vendor"
EOF2
echo '在项目根目录执行 export CARGO_HOME="$PWD/.cargo-local"'
