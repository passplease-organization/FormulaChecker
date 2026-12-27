"""更新发布页。版本来自已测试的可执行文件，Git 标签仅定位发布和源码。"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
from urllib.parse import quote

BEGIN = "<!-- fcheck:release:start -->"
END = "<!-- fcheck:release:end -->"


def gh(*args, data=None):
    return subprocess.check_output(
        ["gh", *args], input=json.dumps(data) if data is not None else None,
        encoding="utf-8",
    )


def release_info(repo, tag):
    try:
        response = gh("api", f"repos/{repo}/releases/tags/{quote(tag, safe='')}")
    except subprocess.CalledProcessError as exc:
        # Only a missing release may be created. Do not mask authorization or network errors.
        if '"Not Found"' in (exc.output or ""):
            return None
        raise
    return json.loads(response)


def changes(repo, tag, sha):
    try:
        result = gh("api", f"repos/{repo}/releases/generate-notes", "--method", "POST",
                    "--input", "-", data={"tag_name": tag, "target_commitish": sha})
        body = json.loads(result).get("body") or ""
        return body.replace(BEGIN, "").replace(END, "").strip()
    except subprocess.CalledProcessError:
        print("::warning::GitHub release notes unavailable / 暂时无法生成变更摘要")
        return ""


def notes(old, version, sha, files, changelog):
    listing = "\n".join(f"- `{name}`" for name in files)
    if changelog:
        changelog = "\n\n## Changes / 变更记录\n\n" + changelog
    section = f"""{BEGIN}
## fcheck {version}

Built from / 构建提交 `{sha[:12]}`{changelog}

**Downloads / 下载**

{listing}

- Linux — Use a DEB or AppImage for amd64 or arm64. / 按 CPU 架构选择 DEB 或 AppImage。
- Windows — Extract the ZIP and run `fcheck.exe --help`. / 解压 ZIP 后在终端运行。
- macOS — The independent workflow adds a tested archive and its own checksum when ready. / 独立测试通过后单独补传程序与校验文件。

Verify the listed downloads with `SHA256SUMS`. / 使用 `SHA256SUMS` 校验上列文件。

Developed by AI, maintained primarily on Linux. / 本项目由 AI 开发，主要维护 Linux。
{END}"""
    old = old or ""
    if BEGIN not in old and END not in old:
        return (old + "\n\n" if old else "") + section
    if old.count(BEGIN) != 1 or old.count(END) != 1 or old.index(BEGIN) > old.index(END):
        raise ValueError("发布说明中的自动维护标记不完整，请保留一对标记")
    return old.split(BEGIN)[0] + section + old.split(END)[1]


def publish(repo, tag, sha, version, folder, *, macos=False, create=False):
    if not tag or not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("缺少发布目标或提交号无效")
    if macos:
        archives = list(folder.glob("fcheck-*-apple-darwin.tar.gz"))
        if len(archives) != 1:
            raise ValueError("需要唯一的 macOS 压缩包")
        files = [archives[0], archives[0].with_suffix(".gz.sha256")]
    else:
        if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
            raise ValueError("程序版本无效")
        files = sorted(p for p in folder.glob("fcheck*") if p.name.endswith(
            (".tar.gz", ".zip", ".deb", ".AppImage")))
        if len(files) != 7 or not all(p.name.startswith(
                (f"fcheck-{version}-", f"fcheck_{version}_")) for p in files):
            raise ValueError("附件数量或版本与核验程序不一致")
        files.append(folder / "SHA256SUMS")
    if not all(p.is_file() and not p.is_symlink() and p.stat().st_size for p in files):
        raise ValueError("缺少发布附件或文件无效")

    for attempt in range(40 if macos else 1):
        info = release_info(repo, tag)
        if not macos or (info and not info["draft"] and
                         any(a["name"] == "SHA256SUMS" for a in info["assets"])):
            break
        time.sleep(15)
    else:
        raise RuntimeError("主发布尚未完成，请稍后重试 macOS 补传")

    ref = "refs/tags/" + quote(tag, safe="")
    current = gh("api", f"repos/{repo}/commits/{ref}", "--jq", ".sha").strip()
    if current != sha:
        raise RuntimeError("标签对应的提交已改变，停止发布")
    title = f"fcheck {version}"
    if not info:
        if not create or macos:
            raise RuntimeError("找不到已有 Release")
        body = notes("", version, sha, [p.name for p in files[:-1]], changes(repo, tag, sha))
        gh("release", "create", "--repo", repo, "--verify-tag", "--title", title,
           "--notes", body, "--", tag, *map(str, files))
        return
    if info["draft"] or info["tag_name"] != tag:
        raise RuntimeError("发布目标是草稿或标签不一致")
    if not macos:
        body = notes(info["body"], version, sha, [p.name for p in files[:-1]], changes(repo, tag, sha))

    # Only replace generated names, skip identical bytes, upload checksums last.
    assets = {a["name"]: a.get("digest") for a in info["assets"]}
    for path in files:
        digest = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
        if assets.get(path.name) == digest:
            continue
        flags = ["--clobber"] if path.name in assets else []
        gh("release", "upload", "--repo", repo, *flags, "--", tag, str(path))
    if not macos and (info["name"] != title or info["body"] != body):
        gh("api", f"repos/{repo}/releases/{info['id']}", "--method", "PATCH",
           "--input", "-", data={"name": title, "body": body})


if __name__ == "__main__":
    publish(os.environ["GITHUB_REPOSITORY"], os.environ["TAG"], os.environ["SOURCE_SHA"],
            os.environ.get("VERSION", ""), Path.cwd(), macos="--macos" in sys.argv,
            create=os.environ["GITHUB_EVENT_NAME"] == "push" and os.environ["GITHUB_REF_TYPE"] == "tag")
