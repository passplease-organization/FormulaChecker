# fcheck · 工程公式推导核验器

让 AI 写出推导依据，让程序逐步核对，让人决定前提是否合理。输入是两份可直接阅读的 Markdown，运行只需要 Python 3.10 或更高版本的标准库。

**给网页版 AI 使用**　上传 [推导写作规范](WRITING_STANDARD.md) 和你的原始资料，请它按规范返回两个完整文件。第一次使用可直接复制这段话。

> 请按照附件《fcheck 推导写作规范》整理我的公式。输出完整的 conditions.md 和 proof.md，保留符号与量纲，列明新增假设。不要把待证明的结论写成前提。无法核验的部分单独说明。没有实际运行程序就不要声称通过。

## 两分钟试用

在解压后的项目根目录执行以下命令。

~~~sh
python3 fcheck.py version
python3 fcheck.py check examples/proof.md
python3 fcheck.py check 混合核验/proof.md --json
~~~

默认使用推导旁的 conditions.md，也可用 --conditions 指定唯一条件文件。中文报告显示首个失败步骤，JSON 适合交给 AI 修订。退出码 0 表示接受，1 表示未通过，2 表示输入或命令错误。

| 想核验的内容 | 条件 | 推导 |
|---|---|---|
| 子表达式替换、定义、求导及形式截断 | [条件](examples/conditions.md) | [推导](examples/proof.md) |
| 流向、分段覆盖和零流量 | [条件](分段核验/conditions.md) | [推导](分段核验/proof.md) |
| 三孔分支展开和合并 | [条件](多孔核验/3孔/conditions.md) | [推导](多孔核验/3孔/proof.md) |
| 任意正整数 k、求和与接口消元 | [条件](符号多孔核验/conditions.md) | [推导](符号多孔核验/proof.md) |
| 局部流向与符号求和混用 | [条件](混合核验/conditions.md) | [推导](混合核验/proof.md) |

**如何理解通过**　结果只对输入文件、当前规则和已声明前提有效。程序信任 AXIOM，不判断物理模型、条件相容性、文字说明和推导是否回答了原问题。拒绝也可能源于暂不支持的语法。先检查条件，再查看对应步骤。

## Docker

本地可用 docker build 构建。正式镜像仅发布到 GitHub Container Registry。将下方路径替换为自己的小写仓库路径，版本号替换为已发布的标签。

~~~sh
docker build -t fcheck:local .
docker run --rm --network none -v "$PWD:/data:ro" fcheck:local check /data/examples/proof.md

IMAGE=ghcr.io/owner/repository:0.6.0
docker pull "$IMAGE"
docker run --rm --network none -v "$PWD:/data:ro" "$IMAGE" check /data/混合核验/proof.md --json
~~~

容器只包含核验程序，输入目录须可由非特权用户读取。若包为私有，请先使用拥有读取权限的 GitHub 账号登录 GHCR。

## 测试、打包和发布

~~~sh
python3 -B scripts/ci.py
python3 -B scripts/package.py
~~~

- 自动发现项目中的 test_*.py，以及任意深度的 conditions.md 与 proof.md 同目录组合。前者按 unittest 运行，后者默认必须通过。负例可放在同一目录，命名为 reject_*.md，预期为 INVALID_STEP 或 MISSING_CONDITION 且退出码为 1，或 invalid_*.md，预期退出码 2。未配对的用例、意外退出码、异常终止和未发现测试都会让流程失败。
- 新测试建议放在 tests/ 下，源码包会携带该目录中的 .py 和 .md 文件。源码包位于 dist/，含两份内核源码、文档、示例、现有回归测试、构建脚本、Dockerfile 与 .github。打包使用明确的文件清单，不收录本地报告、凭据或上级目录。仅打包可分发的内容，公开前请自行确认示例的授权与脱敏。
- 把源码包解压后的内容作为新仓库根目录，确保 .github 与 fcheck.py 同级。推送、PR 和手动运行都会测试，校验解压后的源码包并构建、试运行镜像。源码 ZIP 与 SHA-256 文件可从 Actions 下载。
- 发布时让代码版本与 Git 标签一致，例如 0.6.0 对应 v0.6.0。仅匹配 v主版本.次版本.修订号 的标签推送会上传 ghcr.io/仓库所有者/仓库名:版本号 和对应的 sha-提交号 标签。不会推送 Docker Hub 或覆盖 latest。工作流使用仓库 GITHUB_TOKEN，发布作业需要 packages: write。若组织限制包创建或同名包已存在，须为仓库授予相应权限。
- 用户输入、生成的日志和无关文档不应提交。反馈问题时请通过 GitHub Issues 选择对应表单。

## 文档

[网页版 AI 写作规范](WRITING_STANDARD.md) · [命令与规则参考](用法.md) · [设计宗旨](DESIGN.md) · [开发协作约定](AGENTS.md)
