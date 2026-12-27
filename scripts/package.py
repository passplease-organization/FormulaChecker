"""仅归档独立运行、文档、示例及测试需要的文件。"""
import hashlib
from pathlib import Path
import re
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
FIXED = (
    "fcheck.py", "Cargo.toml", "Cargo.lock", "scripts/install-rust.sh", "Dockerfile", ".dockerignore", ".gitignore",
    "README.md", "AGENTS.md", "DESIGN.md", "WRITING_STANDARD.md", "用法.md",
    "scripts/ci.py", "scripts/package.py", ".github/workflows/build.yml",
    ".github/ISSUE_TEMPLATE/bug.yml", ".github/ISSUE_TEMPLATE/enhancement.yml",
    ".github/ISSUE_TEMPLATE/config.yml",
)
EXAMPLES = ("examples", "倒流核验", "分段核验", "混合核验", "多孔核验", "符号多孔核验")


def sources():
    items = {ROOT / name for name in FIXED}
    items.update((ROOT / "src").rglob("*.rs"))
    items.update(ROOT.glob("test_*.py"))
    for path in EXAMPLES:
        for proof in (ROOT / path).rglob("proof.md"):
            items.update([proof, proof.with_name("conditions.md")])
    for file in (ROOT / "tests").rglob("*"):
        if file.is_file() and file.suffix in {".md", ".py", ".rs"} and not any(
                part.startswith(".") for part in file.relative_to(ROOT).parts):
            items.add(file)
    for file in sorted(items):
        if file.resolve() != file or not file.is_file():
            raise ValueError(f"缺少文件或遇到符号链接 {file.name}")
        yield file


def main():
    version = subprocess.check_output(["cargo", "run", "--locked", "--release", "--", "version"],
                                      cwd=ROOT, text=True).strip().removeprefix("fcheck ")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("版本应为三段数字")
    out = ROOT / "dist"
    out.mkdir(exist_ok=True)
    stem = f"fcheck-{version}"
    target = out / f"{stem}-source.zip"
    with zipfile.ZipFile(target, "w") as z:
        for file in sources():
            info = zipfile.ZipInfo(f"{stem}/{file.relative_to(ROOT).as_posix()}")
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            z.writestr(info, file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
    checksum = hashlib.sha256(target.read_bytes()).hexdigest()
    target.with_suffix(".zip.sha256").write_text(f"{checksum}  {target.name}\n",encoding="ascii")
    print(f"已打包 {target.name}，SHA-256 {checksum}")


if __name__ == "__main__":
    main()
