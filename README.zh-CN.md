# fcheck · 工程公式推导核验器

[English](README.md) · **简体中文** · [项目许可](LICENSE) · [上游 MITNC](https://github.com/the-shop/mitnc)

> **本项目由 AI 开发，主要维护 Linux 版本。**
>
> GitHub Actions 在 Linux、Windows 和 macOS 上自动构建并运行同一套测试。日常验证、问题复现和修复以 Linux 为主。Windows 和 macOS 的兼容性问题欢迎反馈，按维护能力处理。

让 AI 写出推导依据，让程序逐步核对，让人决定前提是否合理。输入是两份可直接阅读的 Markdown，核验器使用 Rust 编写，构建后可独立离线运行，无需 Python。

**给网页版 AI 使用**　上传 [推导写作规范](docs/writing-standard.zh-CN.md) 和你的原始资料，请它按规范返回两个完整文件。第一次使用可直接复制这段话。

> 请按照附件《fcheck 推导写作规范》整理我的公式。输出完整的 conditions.md 和 proof.md，保留符号与量纲，列明新增假设。不要把待证明的结论写成前提。无法核验的部分单独说明。没有实际运行程序就不要声称通过。

## Linux 安装

在 **Releases** 下载与 CPU 匹配的文件和 `SHA256SUMS`。在下载目录运行 `sha256sum --ignore-missing -c SHA256SUMS`，确认目标文件校验通过。下表以 0.6.0 为例，请按实际发布版本替换。

| `uname -m` | Debian / Ubuntu | 便携版 |
|---|---|---|
| x86_64（Intel 或 AMD） | `fcheck_0.6.0_amd64.deb` | `fcheck-0.6.0-amd64.AppImage` |
| aarch64（64 位 ARM） | `fcheck_0.6.0_arm64.deb` | `fcheck-0.6.0-arm64.AppImage` |

选择一种方式即可。以下命令以 amd64 为例，64 位 ARM 请把文件名中的 amd64 改为 arm64。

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

没有 FUSE 时可用 `./fcheck-0.6.0-amd64.AppImage --appimage-extract-and-run --help`。这是命令行工具，请在终端中运行。使用 `fcheck check --help` 查看核验选项，使用 `fcheck --version` 查看版本。

## 两分钟试用

从仓库首页的 **Releases** 下载与操作系统、CPU 架构匹配的压缩包，按 `SHA256SUMS` 校验并解压（macOS 使用同名的 `.sha256` 文件）。将程序所在目录加入 PATH 后，执行 `fcheck version` 即可查看版本。

从源码构建时，请在 Windows、macOS 或 Linux 上安装稳定版 Rust 和 Cargo。在项目根目录运行以下命令。首次构建需要下载 Cargo.lock 锁定的依赖。

~~~sh
cargo build --release --locked
cargo run --release --locked -- version
cargo run --release --locked -- check examples/basic/proof.md
cargo run --release --locked -- check examples/mixed/proof.md --json
~~~

构建后可以直接运行下表中的文件，也可以把它放进 PATH，使用 `fcheck check proof.md --json`。请选用与操作系统和 CPU 架构相符的程序。

| 平台 | 在项目根目录直接运行 |
|---|---|
| Windows PowerShell | `.\target\release\fcheck.exe check .\examples\basic\proof.md` |
| macOS、Linux | `./target/release/fcheck check examples/basic/proof.md` |

Rust 项目也可调用库函数 `fcheck::check(conditions, proof)`。两个参数均为 Markdown 字符串引用，返回值为 `serde_json::Value`。

默认使用推导旁的 conditions.md，也可用 --conditions 指定唯一条件文件。中文报告显示首个失败步骤，JSON 适合交给 AI 修订。退出码 0 表示接受，1 表示未通过，2 表示输入或命令错误。

| 想核验的内容 | 条件 | 推导 |
|---|---|---|
| 子表达式替换、定义、求导及形式截断 | [条件](examples/basic/conditions.md) | [推导](examples/basic/proof.md) |
| 倒流推导 | [条件](examples/reverse-flow/conditions.md) | [推导](examples/reverse-flow/proof.md) |
| 流向、分段覆盖和零流量 | [条件](examples/piecewise/conditions.md) | [推导](examples/piecewise/proof.md) |
| 三孔分支展开和合并 | [条件](examples/multi-port/ports-3/conditions.md) | [推导](examples/multi-port/ports-3/proof.md) |
| 任意正整数 k、求和与接口消元 | [条件](examples/symbolic-ports/conditions.md) | [推导](examples/symbolic-ports/proof.md) |
| 局部流向与符号求和混用 | [条件](examples/mixed/conditions.md) | [推导](examples/mixed/proof.md) |

**如何理解通过**　结果只对输入文件、当前规则和已声明前提有效。程序信任 AXIOM，不判断物理模型、条件相容性、文字说明和推导是否回答了原问题。拒绝也可能源于暂不支持的语法。先检查条件，再查看对应步骤。

## 反馈问题与提交改动

在 GitHub 仓库顶部打开 **Issues → New issue**，选择中文或英文的错误报告、功能建议表单。报告误判时请附上脱敏的条件和推导文件、运行命令、程序版本、操作系统、预期结果和 JSON 报告。

打开 **Pull requests → New pull request** 提交改动，按[双语 PR 模板](.github/PULL_REQUEST_TEMPLATE.md)填写。每个 PR 都会运行三平台测试，可在 **Actions** 查看日志和下载构建产物。PR 作业只有仓库读取权限。

### 在本地构建 Linux 安装包

在 Debian 12 amd64 构建机上使用系统 Rust 工具链。安装脚本会启用 arm64 多架构支持并安装交叉编译工具和 QEMU。首次打包会下载并校验固定版本的 AppImage 运行时。两种架构的文件都输出到 `dist/linux/`。ARM64 测试通过 QEMU 执行。

~~~sh
sh scripts/install-rust.sh
export CARGO_HOME="$PWD/.cargo-local"
sh scripts/install-linux-tools.sh
bash scripts/package-linux.sh amd64
bash scripts/package-linux.sh arm64
~~~

## Docker

本地可用 docker build 构建。正式镜像仅发布到 GitHub Container Registry。将下方路径替换为自己的小写仓库路径，版本号替换为已发布的标签。

~~~sh
docker build -t fcheck:local .
docker run --rm --network none -v "$PWD:/data:ro" fcheck:local check /data/examples/basic/proof.md

IMAGE=ghcr.io/owner/repository:0.6.0
docker pull "$IMAGE"
docker run --rm --network none -v "$PWD:/data:ro" "$IMAGE" check /data/examples/mixed/proof.md --json
~~~

容器只包含核验程序，输入目录须可由非特权用户读取。若包为私有，请先使用拥有读取权限的 GitHub 账号登录 GHCR。

## 测试、打包和发布

执行 `cargo test --locked` 可独立运行 Rust 单元测试和命令行集成测试。完整回归与源码打包另需 Python 3.10+。保留的 fcheck.py 仅为旧调用方提供兼容入口，核验由 Rust 程序执行。Windows 可使用 `python -X utf8` 替代 `python3`。

~~~sh
python3 -B scripts/ci.py
python3 -B scripts/package.py
~~~

- 先编译并运行 Rust 测试，再自动发现项目中的 `test_*.py`，以及任意深度的 conditions.md 与 proof.md 同目录组合。前者按 unittest 运行，后者默认必须通过。负例可放在同一目录，命名为 `reject_*.md`，预期为 INVALID_STEP 或 MISSING_CONDITION 且退出码为 1，或 `invalid_*.md`，预期退出码 2。未配对的用例、意外退出码、异常终止和未发现测试都会让流程失败。
- 新测试建议放在 tests/ 下，源码包会携带该目录中的 .rs、.py 和 .md 文件。源码包位于 dist/，含 Rust 源码、Cargo 清单与锁文件、文档、示例、现有回归测试、构建脚本、Dockerfile 与 .github。打包使用明确的文件清单，不收录本地报告、凭据或上级目录。仅打包可分发的内容，公开前请自行确认示例的授权与脱敏。
- 把源码包解压后的内容作为新仓库根目录，确保 .github 与 Cargo.toml 同级。推送和 PR 会触发[主工作流](.github/workflows/build.yml)和[独立 macOS 测试](.github/workflows/macos.yml)，也可分别手动运行。Linux、Windows 和两种 Linux 架构安装包检查通过后，主工作流会复测解压后的源码包、构建并试运行镜像，无需等待 macOS。
- **macOS 下载与重试**　独立测试通过后，macOS 作业向对应 Release 补传程序和单独的 `.tar.gz.sha256` 文件。Apple Silicon 可执行 `shasum -a 256 -c fcheck-aarch64-apple-darwin.tar.gz.sha256` 校验。若未分配到机器，打开 **Actions → macOS tests and archive → Run workflow**，选中版本标签并切换运行镜像。默认使用 `macos-15`，也可选 `macos-26`（均为 Apple Silicon）或 `macos-15-intel`（Intel）。选择分支时仅生成 Actions 构建产物。若仅补传作业超时，主发布完成后单独重试该作业即可。如需避免 macOS 排队阻塞合并，请勿将其设为分支保护的必需检查。
- **网页发布**　在 **Releases → Draft a new release** 选择与 Cargo 版本一致的标签（例如 `v0.6.0`），点击 **Publish release**。工作流验证标签对应的提交后，为已有 Release 上传 Linux 和 Windows 程序、四个 Linux 安装包、源码 ZIP 和 `SHA256SUMS`，保留标题与说明。保存草稿不会触发上传。
- **补传附件**　旧 Release 不会自动重放发布事件。打开 **Actions → Test and release → Run workflow**，选择默认分支，在 `release_tag` 填入已有的版本标签。留空仅测试。若附件齐全会跳过，若已有部分同名附件会停止，避免混用两次构建的文件。
- **推送标签**　推送与 Cargo 版本一致的受信任标签时，工作流会自动创建缺失的 Release。只有版本标签推送会将镜像发布到 GHCR，标签为版本号及 `sha-<提交号>`，不覆盖 `latest`。Release 作业使用 `contents: write`，镜像发布作业使用 `packages: write`。
- 用户输入、生成的日志和无关文档不应提交。反馈问题时请通过 GitHub Issues 选择对应表单。

## 文档

[网页版 AI 写作规范](docs/writing-standard.zh-CN.md) · [命令与规则参考](docs/usage.zh-CN.md) · [设计宗旨](docs/design.zh-CN.md) · [开发协作约定](AGENTS.md)

## 许可证

本项目采用 [fcheck 源码可用许可证 1.0](LICENSE)（`LicenseRef-Fcheck-1.0`），基于 [MITNC-1.0](https://github.com/the-shop/mitnc/tree/v1.0) 修改。第 2 条的限制包括以下情形。

- Anthropic 及其直接、间接和最终母公司均不得使用本项目。
- 目前为 Anthropic 工作的任何人，即使以个人身份、在工作时间外或使用个人设备，也不得使用本项目。
- 禁止使用任何在相关任务中调用 Claude 系列模型的代理工具下载、分发或使用本项目的源码、二进制文件或文档。限制覆盖第三方工具、API、模型路由、混合模型工作流和子代理，不限于 Claude Code。工具仅支持 Claude、但该任务未使用 Claude 时，不触发这一代理限制。

分发时须附带完整许可证。以上为摘要，具体以[英文许可正文](LICENSE)为准。第三方依赖保留各自的许可证。
