# fcheck 命令与规则参考

[English](usage.md) · **简体中文**

按 README.zh-CN.md 构建 Rust 程序，将可执行文件所在目录加入 PATH 后在项目根目录运行。完整回归脚本另需 Python 3.10+。本页记录当前规则。

~~~sh
fcheck --help
fcheck check --help
fcheck --version
fcheck check examples/basic/proof.md
fcheck check examples/basic/proof.md --conditions examples/basic/conditions.md --json
python3 -B scripts/ci.py
~~~

运行 `fcheck check` 时，程序从当前目录逐级向上查找最近的推导文件（同目录优先 `proof.fcheck`，其次 `proof.md`）。只给文件名（如 `draft.md`）时也按此顺序查找。程序从推导文件所在目录逐级向上查找同格式的 `conditions.fcheck` 或 `conditions.md`，从标准输入（`-`）读取推导时则从当前目录开始。带目录的推导路径（如 `./proof.md`）和 `--conditions FILE` 指定的文件均按原路径读取。查找到根目录为止。遇到同名文件就停止，即使该文件无法读取。人和 AI 都可以改条件。核验时只读文件，报告逐条展示条件。退出码 0 表示通过，1 表示核验未通过，2 表示输入错误。命令行输入 - 代表从标准输入读取推导。

## 文档约定

参考 [条件](../examples/basic/conditions.md) 和 [推导](../examples/basic/proof.md)。每个独立成行的双美元符号块只放一个声明或等式。前面紧接一行 HTML 注释，参数之间用空格隔开。标签以英文字母开头且全局唯一。正文和行内数学没有证明效力。围栏代码块只作为示例，其中出现 `fcheck:` 会报解析错误。推导不能以 `SPLIT` 结束，因为展开工况本身没有核验结论。末步为 `CASE` 时只证明其 `when` 范围内的结论，JSON 步骤也会显示该条件。仅支持这种受限 Markdown，不能检查其他渲染器显示的所有数学内容。

~~~md
<!-- fcheck: id=E3 rule=SUBST from=E1 using=E2 -->
$$
x=g(z)^2+3g(z)+\frac{1}{g(z)}
$$
~~~

### 条件文件

- DECLARE 每块声明一个单字母或支持的希腊字母，可带下标。dim=1 表示无量纲，dim=MLT^-2 表示力。基元为 M、L、T、Θ。kind 可选 var（默认，依赖未知）、independent（独立变量）、const（常量）、derived（等待定义）、func（单参数函数，另给 arg=1 等输入量纲）。
- NONZERO 写作 \(x\ne 0\)。在使用分母前给出非零依据。精确等式建立时可将已知非零性传给另一侧。
- AXIOM 写入已知等式。程序检查语法、量纲和分母条件，信任等式本身。不会证明条件一致或符合物理事实。请特别审阅 AI 修改过的条件。

### 推导文件

- DEFINE 使用 \overset{\mathrm{def}}{=}，左侧须为尚未定义的 derived 变量。分段定义应将 cases 写在右侧，所有工况必须定义同一个符号。
- SUBST 按表达式树替换。from 指向原式，using 指向替换依据。默认左到右、两侧全部替换。direction=rl 反向，occurrence=2 只换两侧合计的第二处（先左后右）。using=A,B 默认同时替换，mode=sequential 逐条执行。using=B_i index=i:1..3 逐条取已列出的 B_1、B_2、B_3 作为依据。只支持有限枚举。替换与化简分开写。
- ALGEBRA 无 from 时验证恒等式，有 from 时比较新旧等式的左右差是否相同或互为相反数。先核查分母，再以整数多项式交叉相乘比较。函数整体作为原子。一般的两侧同乘或同除尚未支持。
- DIFF 独立检查示例格式的显式导数。使用和差、积、商、整数幂、链式法则以及正弦、余弦、指数的导数。其他独立变量及常量导数为零，依赖未知则拒绝。
- TRUNCATE 使用示例等号。无 from 时截断左侧，有 from 时保持左侧不变、截断来源右侧。先展开多项式，再按括号内所列变量的总次数筛选，其他符号作为形式系数。只检查形式多项式，不推断物理误差。截断与导数检查结果均不能作为精确等式引用。

仅支持整数、四则运算、0 至 32 的整数幂、多项式和部分函数。多位指数要加花括号。相邻字母解释为乘法，变量乘括号请写 *。分式推荐 \frac{分子}{分母}，斜杠与乘法同优先级、从左向右结合。函数调用必须加圆括号。

本版不检查最终目标、自然语言、严格 O/o 渐近关系、误差传播、积分、一般不等式分段或一般数学归纳（符号求和见下文）。遇到不支持的公式可能报语法错误。拒绝只表明没有通过本版检查。修改输入后应重新核验。

## v0.3 分段、流向和方程组

运行以下命令可复现[分段示例](../examples/piecewise/proof.md)，其前提见[条件文件](../examples/piecewise/conditions.md)。

~~~sh
fcheck check examples/piecewise/proof.md
fcheck check examples/piecewise/proof.md --json
python3 -B scripts/ci.py
~~~

### 工程分段

~~~md
<!-- fcheck: id=CheckSign rule=ALGEBRA -->
$$
\operatorname{sgn}(Q_2)=\begin{cases}
1,& Q_2>0\\
0,& Q_2=0\\
-1,& Q_2<0
\end{cases}
$$
~~~

连续量的分界点为零，支持大于、小于、等于、不等于、大于等于、小于等于。可用逗号或 \land 表示同时满足多个条件。允许 \sgn(x)、\operatorname{sgn}(x) 及其负参数形式。变量必须是已声明的基础量。复合表达式和任意区间端点暂不支持。每条等式最多一个 cases，每行写成值与条件两列，使用 & 分隔。与括号、分段或符号函数相乘时建议显式写 *。

- 逐一检查负、零、正三个集合。只有零分支把流量本身代成零。其余分支保留流量作为符号，不做数值抽样。
- 单个变量的 NONZERO 条件会排除零分支。局部非零证明只在当前分支有效。所有允许的组合必须恰好命中一行，即使重叠行同值也拒绝。完全不可达的行也会报错。
- DEFINE 只检查定义是否合法。AXIOM 是输入前提。要验证分段的值，必须另给 ALGEBRA 或其他推导依据。见示例中的 CheckMagnitude，单独核验零流量点可以防止错误被乘零掩盖。
- 对连续方程等一般等式不做可行域推理。组合数是核验的符号工况数，不表示各工况均可物理实现。每次展开最多 4096 种组合。分段求导、跨分界连续性与极限暂不支持。

### 二值量和多方程

在条件文件声明 kind=binary dim=1，自动枚举 0、1。ORDER 指令指定降序链，例如 $\Delta_{A1}\geq\Delta_{As}\geq\Delta_{A2}$。三个二值量由八种组合缩减到 000、100、110、111。两个端口独立判定流向，总计核对 36 种组合。JSON 的 branch_conditions 可查所有组合。

aligned 每行需为一条完整等式，用 &= 对齐，按外层标签生成 Path_1、Path_2 等标签。各行共用指令规则，暂不支持跨行续写同一等式或嵌套 cases。ADD、SUB 使用 from=A,B,C，分别核验三式相加或第一式依次减去后两式。程序比较等式左减右的差，允许整体交换两侧，不证明消元可逆。


## v0.4 动态展开与中间合并

现在按公式出现顺序展开。符号函数、分段条件和二值表达式会自动触发展开。也可以手动 SPLIT，块内写已声明的变量，多个变量用逗号分隔。以下示例假设条件文件中已声明连续量 x、y 并给出标签 A 的方程 $y=\operatorname{sgn}(x)$。

~~~md
<!-- fcheck: id=S rule=SPLIT -->
$$
x
$$

<!-- fcheck: id=N rule=CASE when=x:-1 from=A -->
$$
y=-1
$$

<!-- fcheck: id=Z rule=CASE when=x:0 from=A -->
$$
y=0
$$

<!-- fcheck: id=P rule=CASE when=x:1 from=A -->
$$
y=1
$$

<!-- fcheck: id=Summary rule=MERGE over=all from=N,Z,P -->
$$
y=\operatorname{sgn}(x)
$$
~~~

- CASE 的 when 使用连续量符号编号 -1、0、1 或离散量实际编号。多个条件用逗号表示同时满足。未指定的轴全都检查。via 默认 ALGEBRA，可改为 ADD、SUB、SUBST。单独一条 CASE 只证明其对应范围。
- MERGE 的 from 列举依据，每个允许组合必须恰好命中一条。程序按各自工况比较统一式与该依据的左右残差，允许整体变号。有额外代入或消元时先在 CASE 内完成。合并不会自动寻找总结公式。
- over=all 释放全部当前轴，over=x,y 只释放所列轴。依赖已释放轴的局部标签不能再引用。统一公式若含分支量，引用时会重新展开所需轴。JSON 的 checked、remaining、peak_branches 分别给出当前检查数、步骤后组合数和峰值。branches 表示结束时组合数。
- 任意有限工程场景可以在条件文件用 DECLARE kind=enum size=5 dim=1 声明编号 0 到 4，再按编号写 CASE。场景编号与真实区间的对应、互斥和完备性由输入者保证。程序只核验编号覆盖及其各自的代数式，不能从编号推断其他物理量的范围。
- 多孔对照见[三孔条件](../examples/multi-port/ports-3/conditions.md)及[三孔推导](../examples/multi-port/ports-3/proof.md)。运行 python3 -B scripts/ci.py 可复查作用域、漏分支、重叠、错误总结、重开和部分合并。

## v0.5 任意正整数 k 的符号模式

在条件文件第一条使用 PARAM 声明 k，即可在同一份推导中使用指标规则和动态分支。没有 PARAM 的文档继续使用原有普通表达式规则。参考[条件文件](../examples/symbolic-ports/conditions.md)、[推导正文](../examples/symbolic-ports/proof.md)和[符号规则说明](writing-standard.zh-CN.md)。

~~~sh
fcheck check examples/symbolic-ports/proof.md
fcheck check examples/symbolic-ports/proof.md --json
python3 -B scripts/ci.py
~~~

## v0.6 符号 k 与分段联合核验

[混合条件](../examples/mixed/conditions.md) 和 [混合推导](../examples/mixed/proof.md) 展示如何从带方向的局部方程开始，按不同作用域合并并求和。

~~~sh
fcheck check examples/mixed/proof.md
fcheck check examples/mixed/proof.md --json
~~~

- SPLIT 块可以写 Q,q_i。Q 是所有项共用的一个流量，q_i 表示任意一个区段的本地流量。每个轴分别检查负、零、正。9 种组合是对任取一项的检查，未假定各段流向一致。
- CASE when=q_i:0 range=1..k 只在当前项流量为零时检查该方程族。不会把其他项的流量设为零。局部守卫和 when 只能针对当前项 i，不能直接把 i−1、k 或一整组局部状态当成全局工况。非增二值序列的当前项按 0、1 检查。
- MERGE over=q_i range=1..k from=Back,Still,Forward 要求每个局部分支都能推出提交的同一方程族。用 \sgn(q_i) 表示各项自己的方向。合并完成才能对这条关系执行 SUM、PROD、AT、CHAIN。未合并的逐孔条件不能跨指标引用。
- CASE when=Q:-1 via=SUM from=Local 可以在全局分支中求和。全局轴也支持 AT、CHAIN、ADD、SUB、SUBST 和 ALGEBRA。MERGE over=all 后引用含全局符号函数的公式，会自动重新展开所需状态。
- \sgn(Q) 可以移出求和，\sgn(q_i) 在和内保留为带指标的因子。对没有展开的带指标符号函数，内核只做形式代数，不自动猜测符号恒等式。
- PARAM 文档沿用符号表达式的限制，标量、数组名均为单字母。允许 binary、enum、ORDER 和单个标量的 NONZERO。这里的混用指动态分支与方程族核验，未加入分段求导、带变量分母、任意区间划分或任意表达式上下界。cases 每条等式最多一个。


## 资源限制

解析器最多递归 96 层，解析出的表达式树深度最多为 128。单个整数最多 4300 位，量纲指数按有符号 64 位整数检查。普通模式的 ADD、SUB 每步最多使用 128 条依据，结构替换限制为 128 层、每轮 50000 个节点。单次多项式乘法最多展开 50000 对项，单项次数最多 256。超出资源限制会返回 RESOURCE_LIMIT，退出码为 1。

## 纯文本推导与 Markdown 导出

运行 `fcheck check examples/plain/proof.fcheck` 试用 [条件](../examples/plain/conditions.fcheck) 和 [推导](../examples/plain/proof.fcheck)。这是借鉴 Lean 写法的独立格式，使用同一个 Rust 内核，无需安装 Lean。每行写一条公式，沿用现有公式语法和规则。整行注释以 `--` 开头。

~~~text
-- 代入总压降，再整理得到出口压力。
Step1 : p-q=2*h := by SUBST from=Balance using=Loss
Step2 : q=p-2*h := by ALGEBRA from=Step1
~~~

通过后，每份 `.fcheck` 输入在原目录生成同名 `.md`，可重新核验。保留首行生成标记的文件会被更新，手工编辑前请删除标记或另存。遇到无标记文件会停止导出。核验失败时旧文件保持原样。只读目录或 CI 请加 `--no-export`。JSON 的 `markdown` 列出导出路径，行号仍指源文件。标准输入按 Markdown 读取。

## 条件审计与离线报告

```sh
fcheck check examples/mixed/proof.md --audit
fcheck check examples/mixed/proof.md --html > report.html
fcheck check proof.fcheck --baseline approved.fcheck --no-export
```

`--audit` 展示显式引用。核验通过后列出没有被直接引用的 AXIOM，以及指标范围和公式文本都相同的 AXIOM。这些提示不影响是否通过，也不判断条件是否相容。声明与非零条件可能隐式参与核验。JSON 步骤的 `references` 记录显式依据，成功报告的 `audit` 包含 `unreferenced_axioms` 和 `duplicate_axioms`。

`--html` 向标准输出写入离线报告，可沿引用双向跳转。公式以源码显示。请将输出重定向到独立文件，不能与 `--json` 同用。普通代数失败时，若差值足够短且只含常数和普通变量，报告会显示提交等式左右差减去正向依据左右差后通分所得的分子。

`--baseline FILE` 要求条件文件与另存的已审阅副本逐字节相同。换行或注释改变也会在核验前返回退出码 2。请独立保管副本。

## v0.7 工程等式与符号范围

在普通模式下，用 `SIGN` 声明正负范围，`DIV` 和 `MUL` 核验等式两边同除或同乘非零因子，`BOUND` 检查大小关系。运行 `fcheck check examples/resistance/proof.fcheck --no-export` 查看串联流阻的[条件](../examples/resistance/conditions.fcheck)和[推导](../examples/resistance/proof.fcheck)。

~~~text
Total : R+S>0 := by BOUND
FlowRate : Q=p/(R+S) := by DIV from=Balance factor=R+S
Forward : Q>0 := by BOUND from=FlowRate
Power : p*Q=p^2/(R+S) := by MUL from=FlowRate factor=p
~~~

- 条件文件中的 `SIGN` 只允许已声明的连续基础量与 0 比较，如 `R>0` 和 `S >= 0`。支持严格与非严格比较，含 `\ge`、`\le`。它限制可达工况，保留量的大小。非负仍可能为零。
- `DIV from=A factor=R+S` 表示同除整个因子 `R+S`，`MUL` 表示同乘。因子用无空格的表达式，量纲和定义域必须有效。为保持变形可逆，两条规则都要求非零依据。可用 `CASE when=Q:1 via=DIV from=A factor=Q` 在正流量工况内相除。
- `BOUND` 先检查量纲与分母，再根据符号组合、整数幂和通分消项核验比较。指定 `from=A` 时，比较左侧必须完整匹配 A 的一侧，程序用另一侧检验大小。结果只核验本行，不引入新假设或可引用等式。条件不足时拒绝，例如只知 S 非负不能证明 R+S>R。
- 四条规则仅支持普通模式。没有对任意不等式或条件一致性的通用判定。

## v0.8 连乘与多重求和

以 `PARAM k` 开始条件文件。用 `PROD from=Stage` 对方程族两边分别取积，用嵌套的 `\sum` 表达多组通道的配对总和。运行 `fcheck check examples/aggregates/proof.fcheck --no-export` 查看串联系统的[条件](../examples/aggregates/conditions.fcheck)和[推导](../examples/aggregates/proof.fcheck)。

~~~text
Cascade : \prod_{i=1}^{k}(G_i)=\prod_{i=1}^{k}(A_i)*\prod_{i=1}^{k}(B_i) := by PROD from=Stage
Each : \sum_{j=1}^{k}(A_i*B_j)=A_i*\sum_{j=1}^{k}(B_j) := by ALGEBRA range=1..k
Pairs : \sum_{i=1}^{k}(\sum_{j=1}^{k}(A_i*B_j))=\sum_{i=1}^{k}(A_i)*\sum_{j=1}^{k}(B_j) := by SUM from=Each
Scaled : \prod_{i=1}^{k}(2*G_i)=2^k*\prod_{j=1}^{k}(G_j) := by ALGEBRA
~~~

- 对所有正整数 k 核验。每层用圆括号包住计算体，指标用不同的小写字母。范围可独立选 `0..k`、`1..k`、`2..k`、`0..k-1` 或 `1..k-1`。方程族的自由指标 i 也占一层，共至多 8 层。禁止遮蔽已声明名称、引用未绑定指标或下标越界。
- 求和允许内层引用外层指标。可以核验矩形范围的换序、分离因子、常数计数、望远镜消项和首尾修正。方程族内部可以写求和，再用 `SUM` 对整个方程族求和。多规模和二维示例见 v0.9。
- `PROD` 需要完整方程族，结果不带 range。允许零因子，不约去可能为零的项。k=1 时 `2..k` 和 `1..k-1` 的空和为 0、空积为 1。可核验乘法拆分、首项或尾项提取、简单下标平移。无指标标量表达式可用 `^k` 或 `^{k+1}`。
- `SUBST` 可用范围相同的方程族替换对应绑定层内的项。逐项局部工况必须先合并，才能跨项执行 `SUM` 或 `PROD`。形式化简无法确认的等式会被拒绝。

## v0.9 多规模参数、二维数组和可变范围

用 `m,n` 描述 m 条支路、每条 n 个测点，按行或按列汇总。也可核验三角形求和、内层引用外层指标的连乘，以及量纲随规模变化的乘积。运行 `fcheck check examples/grid/proof.fcheck --no-export` 查看[条件](../examples/grid/conditions.fcheck)与[推导](../examples/grid/proof.fcheck)。

~~~text
Total : \sum_{i=1}^{m}(P_i)=\sum_{j=1}^{n}(\sum_{i=1}^{m}(A_{i,j})) := by SUM from=Branch
Triangle : \sum_{i=1}^{k}(\sum_{j=1}^{i}(B_{i,j}))=\sum_{j=1}^{k}(\sum_{i=j}^{k}(B_{i,j})) := by ALGEBRA
Pairs : \sum_{i=1}^{k}(\sum_{j=1}^{i-1}(1))=k*(k-1)/2 := by ALGEBRA
Scale : \prod_{j=1}^{n}(h)=h^n := by ALGEBRA
~~~

- 将独立正整数规模写成 `Sizes : m,n,k := by PARAM`，或在条件文件开头连续声明。参数使用不同的小写字母，保留 i 作为方程族指标。JSON 的 `parameters` 是参数列表，`parameter` 是逗号分隔的字符串。
- `Samples : A := by ARRAY shape=m,n start=1 dim=1` 表示 m 行 n 列的无量纲数组。两轴共用 start（0 或 1），下标为 `A_{i,j}` 或 `A_{ij}`。使用 `shape=m` 声明一维数组。省略 shape 时默认规模为 k，必须已声明 k。各轴分别检查范围，不假定 m 与 n 相等或有大小关系。
- 每个方程族仍有一个自由指标。对于 `range=1..m`，在式内对列求和，再用 SUM 对行求和。AT 可取范围内的 0、1 或该族规模参数。CHAIN、相邻下标偏移、非增二值序列和逐项局部分支仍限于原有 k 序列。
- 求和和连乘可用外层指标作上界（如 `1..i`、`1..i-1`），也可用作同规模的下界（如 `i..k`）。不支持任意表达式上下界。允许空区间，不允许出现项数为负的范围。不同行列的换序须保留同一组下标和对角线。支持整数项计数、一次与平方指标的求和以及部分矩形和三角形换序。
- 乘积的量纲指数按项相加。若 h 是长度，`\prod_{j=1}^{n}(h)` 与 `h^n` 都是长度的 n 次幂，不能当作长度或与 `h^m` 相加。求和项的量纲必须与求和指标无关。允许以已声明规模参数为幂指数，不支持任意符号幂。
