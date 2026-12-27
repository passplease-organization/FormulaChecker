# fcheck

**English** · [简体中文](README.zh-CN.md) · [Project license](LICENSE) · [Upstream MITNC](https://github.com/the-shop/mitnc)

> **Developed by AI. Linux is the primary maintenance platform.**
>
> GitHub Actions builds and tests fcheck on Linux, Windows and macOS. Day-to-day verification, issue reproduction and fixes focus on Linux. Windows and macOS reports are welcome and handled as capacity allows.

fcheck checks engineering derivations one step at a time. It reads assumptions from `conditions.md` and replays the steps in `proof.md`. The Rust executable works offline without Python. Reports use Chinese text, with machine-readable status codes and step labels in JSON.

## Linux installation

Download a package and `SHA256SUMS` from **Releases**. Run `sha256sum --ignore-missing -c SHA256SUMS` in the download directory and check the result for your file. Replace 0.6.0 with the published version.

| `uname -m` | Debian / Ubuntu | Portable |
|---|---|---|
| x86_64 (Intel or AMD) | `fcheck_0.6.0_amd64.deb` | `fcheck-0.6.0-amd64.AppImage` |
| aarch64 (64-bit ARM) | `fcheck_0.6.0_arm64.deb` | `fcheck-0.6.0-arm64.AppImage` |

Pick one of the following methods. These examples use amd64. On 64-bit ARM replace amd64 with arm64 in the filenames.

**Debian / Ubuntu**

~~~sh
sudo apt install ./fcheck_0.6.0_amd64.deb
fcheck --help
~~~

**AppImage**

~~~sh
chmod +x fcheck-0.6.0-amd64.AppImage
./fcheck-0.6.0-amd64.AppImage --help
~~~

Without FUSE, use `./fcheck-0.6.0-amd64.AppImage --appimage-extract-and-run --help`. Run this CLI tool in a terminal. Use `fcheck check --help` for verification options and `fcheck --version` for the version.

## Quick start

Open **Releases** on the repository home page. Download the archive for your operating system and CPU, verify it against `SHA256SUMS` (the separate `.sha256` file on macOS), and extract it. Run `fcheck version` after adding the executable to your PATH.

To build from source, install stable Rust with Cargo and run these commands in the repository root. The first build downloads the dependencies pinned in `Cargo.lock`.

~~~sh
cargo build --release --locked
cargo run --release --locked -- version
cargo run --release --locked -- check examples/basic/proof.md
cargo run --release --locked -- check examples/mixed/proof.md --json
~~~

| Platform | Run the compiled executable |
|---|---|
| Linux and macOS | `./target/release/fcheck check examples/basic/proof.md` |
| Windows PowerShell | `.\target\release\fcheck.exe check .\examples\basic\proof.md` |

By default fcheck reads `conditions.md` next to the proof. Use `--conditions FILE` to specify another file or `-` to read the proof from standard input. Exit code `0` means verified, `1` means verification failed and `2` indicates an input or command error. Rust callers can use `fcheck::check(conditions, proof)` with two Markdown strings to obtain a `serde_json::Value`.

## Examples

| Topic | Assumptions | Derivation |
|---|---|---|
| Substitution, definitions, differentiation and formal truncation | [Conditions](examples/basic/conditions.md) | [Proof](examples/basic/proof.md) |
| Reverse flow | [Conditions](examples/reverse-flow/conditions.md) | [Proof](examples/reverse-flow/proof.md) |
| Piecewise coverage and zero flow | [Conditions](examples/piecewise/conditions.md) | [Proof](examples/piecewise/proof.md) |
| Splitting and merging branches for three ports | [Conditions](examples/multi-port/ports-3/conditions.md) | [Proof](examples/multi-port/ports-3/proof.md) |
| Symbolic sums for any positive integer k | [Conditions](examples/symbolic-ports/conditions.md) | [Proof](examples/symbolic-ports/proof.md) |
| Local flow directions and symbolic sums | [Conditions](examples/mixed/conditions.md) | [Proof](examples/mixed/proof.md) |

**What a pass means.** fcheck accepts `AXIOM` statements as given. Review the physical model, consistency of assumptions, prose and relevance of the result yourself. Unsupported syntax may also cause a rejection. Start with the assumptions and the first failing step.

To prepare a derivation with an AI assistant, attach the [writing standard](docs/writing-standard.md) and your source material. Try this prompt.

> Return complete conditions.md and proof.md files following the attached fcheck writing standard. Preserve symbols and dimensions. List new assumptions and keep the target conclusion out of the premises. Identify anything you could not verify. Only claim a pass if you ran fcheck.

## Issues and pull requests

Open **Issues → New issue** on GitHub and choose a bug report or feature request in English or Chinese. For a wrong verdict, include sanitized input files, the command, version, operating system, expected result and JSON report. Remove credentials and unpublished data before posting.

Open **Pull requests → New pull request** to propose a change. Use the [bilingual PR template](.github/PULL_REQUEST_TEMPLATE.md). The [main workflow](.github/workflows/build.yml) runs on Linux and Windows. A separate [macOS workflow](.github/workflows/macos.yml) runs the same tests. Both run on PRs, branch pushes and version tags. Each can be started manually. Check **Actions** for logs and downloads. PR jobs have read-only repository permissions.

## Tests and packaging

~~~sh
cargo test --locked
python3 -B scripts/ci.py
python3 -B scripts/package.py
~~~

Cargo runs Rust unit and integration tests. The full regression suite and packaging scripts also require Python 3.10+. On Windows use `python -X utf8` in place of `python3`. The compatibility module `fcheck.py` calls the Rust executable.

The CI script runs Rust tests, discovers `test_*.py` suites and checks Markdown pairs at any depth. Every `conditions.md` needs an adjacent `proof.md` that passes. Place negative cases alongside them. Files named `reject_*.md` must return `INVALID_STEP` or `MISSING_CONDITION` with exit code 1. Files named `invalid_*.md` must return `PARSE_ERROR` with exit code 2. Missing pairs, crashes, unexpected results and empty discovery fail CI.

Add regression tests under `tests/`. The source ZIP and SHA-256 checksum go to `dist/`. Review redistribution rights and remove sensitive data before publication.

### Build Linux packages locally

Use the system Rust toolchain on Debian 12 amd64. The setup script enables arm64 multiarch and installs the cross compiler and QEMU. The first build fetches a pinned AppImage runtime and verifies its checksum. Both builds write to `dist/linux/`. ARM64 smoke tests run under QEMU.

~~~sh
sh scripts/install-rust.sh
export CARGO_HOME="$PWD/.cargo-local"
sh scripts/install-linux-tools.sh
bash scripts/package-linux.sh amd64
bash scripts/package-linux.sh arm64
~~~

## Docker and releases

~~~sh
docker build -t fcheck:local .
docker run --rm --network none -v "$PWD:/data:ro" fcheck:local check /data/examples/basic/proof.md
~~~

The container runs as an unprivileged user and needs read access to the mounted files. For published images use `ghcr.io/owner/repository:0.6.0` with your lowercase repository path and a published version. Private packages require GHCR authentication.

After Linux and Windows tests and both Linux package checks pass, Linux retests the extracted source archive and builds and smoke-tests the container. The main workflow never waits for a macOS runner.

**macOS downloads.** The independent workflow adds a tested macOS archive and its own `.tar.gz.sha256` file to the matching release. Use `shasum -a 256 -c fcheck-aarch64-apple-darwin.tar.gz.sha256` for Apple Silicon. If a hosted runner is unavailable, open **Actions → macOS tests and archive → Run workflow**, select the version tag and try another runner. The default is `macos-15` (Apple Silicon). Choose `macos-26` for another Apple Silicon image or `macos-15-intel` for an Intel build. Branch runs only produce Actions artifacts. If only the attachment step timed out, retry that job after the main release completes. Keep macOS checks optional in branch protection if runner availability should not block merges.

- **Publish on GitHub.** In **Releases → Draft a new release**, select a tag matching the Cargo version, such as `v0.6.0`, and click **Publish release**. After verifying the tagged commit, the workflow attaches Linux and Windows executable archives, four Linux packages, the source ZIP and `SHA256SUMS`. It keeps your title and notes. Saving a draft does not trigger an upload.
- **Backfill an existing release.** Earlier publication events do not replay automatically. Go to **Actions → Test and release → Run workflow**, select the default branch and enter the existing version tag in `release_tag`. Leave it blank for tests only. Complete sets are skipped. Partial filename conflicts stop the upload to prevent mixing builds.
- **Push a version tag.** Pushing a trusted tag matching the Cargo version creates the release if missing. Only a version tag push publishes the tested image to GHCR under the version and `sha-<commit>` tags. It leaves `latest` unchanged. The release job needs `contents: write` and the image job needs `packages: write`.

## Documentation

[Writing standard](docs/writing-standard.md) · [Usage and rules](docs/usage.md) · [Design](docs/design.md) · [Contributor instructions in Chinese](AGENTS.md)

## License

The [fcheck Source-Available License 1.0](LICENSE) (`LicenseRef-Fcheck-1.0`) is a modified version of [MITNC-1.0](https://github.com/the-shop/mitnc/tree/v1.0). Section 2 includes these restrictions.

- Anthropic and its direct, intermediate and ultimate parent companies may not use this project.
- Anyone currently working for Anthropic is excluded even when acting privately, outside working hours or on personal devices.
- No one may use an agent that invokes any Claude model during the relevant task to download, distribute or use the project's source, binaries or documentation. This covers third-party tools, APIs, routers, mixed-model workflows and sub-agents, regardless of branding. Merely supporting Claude does not trigger this restriction if the task uses no Claude model.

Redistributions must include the complete license. The [full terms](LICENSE) govern. Third-party dependencies retain their own licenses.
