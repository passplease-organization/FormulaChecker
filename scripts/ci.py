"""自动发现已有单元测试和 推导输入。只读运行，不执行示例生成器。"""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
SKIP = {"target", ".git", ".venv", "venv", "dist", "build", "__pycache__", "node_modules"}


def files():
    for path, dirs, names in os.walk(ROOT):
        dirs[:] = sorted(d for d in dirs if d not in SKIP and not d.startswith("."))
        for name in sorted(names):
            yield Path(path) / name


def main():
    os.chdir(ROOT)
    sys.path.insert(0, str(ROOT))
    from fcheck import BINARY, build
    build()
    subprocess.run(["cargo", "test", "--locked", "--release", "--target-dir", "target"], check=True)
    suite = unittest.TestSuite()
    inputs = []
    errors = []
    for index, file in enumerate(files()):
        if file.match("test_*.py"):
            # 不要求子目录含 __init__.py，允许不同目录有同名测试。
            name = "case_" + str(index)
            spec = importlib.util.spec_from_file_location(name, file)
            module = importlib.util.module_from_spec(spec)
            sys.modules[name] = module
            sys.path.insert(0, str(file.parent))
            try:
                spec.loader.exec_module(module)
                suite.addTests(unittest.defaultTestLoader.loadTestsFromModule(module))
            finally:
                sys.path.pop(0)
        elif file.suffix in {".md", ".fcheck"} and file.stem == "conditions" and not file.with_stem("proof").is_file():
            errors.append(f"{file.relative_to(ROOT)} 缺少同目录 proof{file.suffix}")
        elif file.suffix in {".md", ".fcheck"} and (file.stem == "proof" or file.stem.startswith(("reject_", "invalid_"))):
            expected = 0 if file.stem == "proof" else (1 if file.name.startswith("reject_") else 2)
            inputs.append((file.relative_to(ROOT), expected))
    count = suite.countTestCases()
    if count:
        if not unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful():
            errors.append("单元测试失败")
    if not count and not inputs:
        errors.append("未发现任何测试")
    for file, expected in inputs:
        if not file.with_stem("conditions").is_file():
            errors.append(f"{file} 缺少同目录 conditions{file.suffix}")
            continue
        proc = subprocess.run([BINARY, "check", str(file), "--json", "--no-export"],
                              capture_output=True, encoding="utf-8", timeout=120)
        try:
            data = json.loads(proc.stdout)
            status = data["status"]
        except (ValueError, KeyError, TypeError):
            errors.append(f"{file} 核验器异常退出 {proc.returncode}，未返回有效报告")
            continue
        valid = (status == "VERIFIED" if expected == 0 else
                 status in {"INVALID_STEP", "MISSING_CONDITION"} if expected == 1 else status == "PARSE_ERROR")
        print(f"{file} 退出码 {proc.returncode}，{status}")
        if proc.returncode != expected or not valid:
            errors.append(f"{file} 预期退出码 {expected}，失败步骤 {data.get('first_error',{}).get('label')}")
    print(f"单元测试 {count} 项，推导输入 {len(inputs)} 份")
    for err in errors:
        print(err, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
