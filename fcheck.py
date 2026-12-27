"""供旧测试及调用者使用的兼容入口。所有核验逻辑均在 Rust 中。"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
BINARY = ROOT / "target" / "release" / ("fcheck.exe" if os.name == "nt" else "fcheck")


def build():
    subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", "target"],
                   cwd=ROOT, check=True)


def check(conditions, proof):
    if not BINARY.is_file():
        build()
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as folder:
        cond = Path(folder) / "conditions.md"
        cond.write_text(conditions, encoding="utf-8", newline="")
        proc = subprocess.run([BINARY, "check", "-", "--conditions", cond, "--json"],
                              input=proof.encode("utf-8"), stdout=subprocess.PIPE, timeout=120)
        result = json.loads(proc.stdout)
        expected = {"VERIFIED": 0, "PARSE_ERROR": 2}.get(result["status"], 1)
        if proc.returncode != expected:
            raise RuntimeError(f"报告与退出码不一致 {proc.returncode}")
        return result


if __name__ == "__main__":
    build()
    raise SystemExit(subprocess.call([BINARY, *sys.argv[1:]]))
