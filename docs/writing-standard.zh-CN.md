# fcheck 0.9 推导写作规范

[English](writing-standard.md) · **简体中文**

这份文件可单独交给网页版 AI。以下指令面向推导作者。目标是交付可由 fcheck 直接读取、可由人逐步审阅的受限 Markdown。

## 1. 交付约定

1. 首先列出你新加或更改的假设，尤其是符号方向、流量为零、分母非零、几何范围和近似。没有变化就写“未新增假设”。人和 AI 都可以提出条件，但不可将待证目标或等价改写塞进条件文件。
2. 输出两份完整 UTF-8 纯文本，先 conditions.md，后 proof.md。用文件名作标题，每个文件单独放在一个 markdown 代码围栏中，方便用户复制。保存时只复制围栏内部。保存后的文件中，公式和 fcheck: 指令不得包在代码围栏内。推导不能以 SPLIT 结束。跨分支结论须用 MERGE 核验。
3. conditions.md 是唯一条件来源，依次写声明、定义域条件和基础关系。proof.md 从第一步写到最后一步，不能用省略号代替步骤。每步前用一句中文说明依据。每个公式只做一个可识别的操作。
4. 最后用正文列出未核验内容和原因。缺资料时给出可核验的完整前缀，列出待补的条件。没有真正执行 fcheck，写“尚未运行核验”。不虚构日志或承诺通过。
5. 用户提供失败报告时，先定位 first_error 的文件、标签、行号、分支和原因。修订时保持已有符号与标签稳定，重新输出受影响文件的完整内容。不要为通过而悄悄改变问题或定义域。

## 2. 文件语法

每个数学块前必须有一行 HTML 指令。指令与公式之间只能有空行。两个美元符号必须独占一行，不能使用行内大公式、方括号数学环境、自动编号或 Word 公式。示例中的反斜杠按原样输出，无需像 JSON 一样再转义。

~~~text
<!-- fcheck: id=E3 rule=SUBST from=E1 using=E2 -->
$$
x=g(z)+g(z)^2
$$
~~~

- id 以英文字母开头，后续只用字母、数字、下划线。两文件共享命名空间，不能重名。引用只指向先前出现的标签。
- rule 使用大写。参数按键值对书写，以空格分隔。键、等号、值之间不能加空格，多项用英文逗号连接，值内不留空格。不要自创 dir、goal、assume 等参数。
- 一个块放一个声明或一条等式。需要多行时直接换行。aligned 可容纳同一指令下的多条完整等式，用 &= 对齐，行间双反斜杠，引用标签为原标签加 _1、_2 等。不要嵌套 cases。
- 正文和行内数学只供阅读。所有参与后续计算的关系都必须写入带标签的公式块。不要把未证明的关系藏在正文中。
- 整数、显式乘号 *、加减号、圆括号、正整数幂和 \frac{分子}{分母} 优先。小数改写为精确分数。多位幂用花括号。不要写变量紧接圆括号表示乘法。一个普通符号用一个拉丁字母，附加说明写在正文。避免 \boxed、\displaystyle、\label、单位文本、宏定义和多重下标。
- 开始前决定是否需要符号 k。普通模式不写 PARAM。任意数量方程、符号求和、指标平移需要在条件文件首条声明 PARAM，此时仍可使用分支。

## 3. 条件和基础规则

| 位置 | 指令及参数 | 公式与含义 |
|---|---|---|
| 条件 | DECLARE dim=L^3T^-1 | 单个符号，如 Q。量纲基元 M、L、T、Θ，无量纲为 1，指数紧跟 ^ |
| 条件 | DECLARE kind=binary dim=1 | 二值变量，自动检查 0、1 |
| 条件 | DECLARE kind=enum size=4 dim=1 | 自定义工况编号 0 到 3。必须在条件正文交代各编号及其覆盖假设 |
| 条件 | ORDER | 二值变量降序链，如 a\ge b\ge c |
| 条件 | NONZERO | 例如 S\ne 0。在使用分母之前给出。符号模式只支持单个标量非零声明 |
| 条件 | AXIOM | 用户给出的基础等式或明确说明来源的建模假设 |
| 推导 | ALGEBRA | 无依据时核对恒等式。带 from=A 时核对新旧等式的左减右相同或互为相反数 |
| 推导 | ADD from=A,B 或 SUB from=A,B | 左右两边分别相加或相减，SUB 按列出顺序依次相减 |
| 推导 | SUBST from=A using=B | B 的左侧结构在 A 两边全部替换为 B 的右侧。反向加 direction=rl。替换后另起 ALGEBRA 步骤化简 |

普通模式还允许以下写法。

- DECLARE kind=func dim=1 arg=1 声明单参数函数，arg 是输入量纲。函数作用写 f(y)。普通变量可附下标，如 Q_1。变量依赖未知时不要擅自视为常量。
- DECLARE kind=derived dim=1 预留新符号。推导中用 DEFINE 和 u\overset{\mathrm{def}}{=}x+y，仅定义一次。分段定义应将 cases 写在右侧，所有工况必须定义同一个符号。
- SUBST 可用 occurrence=2 指定第几处，先左后右；using=A,B 默认同时替换，mode=sequential 依次替换。using=A_i index=i:1..3 只引用明确列出的三条等式。
- DIFF 只作独立导数检查。自变量先声明 kind=independent，固定量声明 kind=const。例为 \frac{\mathrm{d}}{\mathrm{d}x}(x^2)=2x。可使用 \sin(x)、\cos(x)、\exp(x)。
- TRUNCATE 的形式截断写作 (1+h)^2\overset{\operatorname{drop}_{\ge 2}(h)}{=}1+2h。多个扰动用逗号列出，按总次数筛选。只支持多项式。DIFF、TRUNCATE 的结果不能作为精确等式引用。不要将形式截断描述为已有误差界。

## 4. 任意正整数 k

单规模示例的首条条件用 rule=PARAM，块内写 k。无需给 k 赋值。标量与序列各用单个字母，预留 i、k，不要混用同名标量与数组。定义范围前先说明端点含义。

- ARRAY start=0 dim=L^3T^-1 声明从 0 到 k 的数组，公式块中只放数组名 F。start=1 表示从 1 到 k。二值非增序列可加 kind=descending_binary，量纲须为 1。仅给出实际成立的顺序。
- 方程族在指令中写 range=1..k，块内直接写 F_{i-1}-F_i=q_i，不要在等号后附“任意 i”的数学文本。可用 0..k、1..k、2..k、0..k-1、1..k-1。每个下标对 k=1 也须合法。支持 i、i-1、i+1、0、1、k 和合法端点偏移。
- SUM from=A 把 A 的整个方程族求和，结果不再带 range。求和体须有圆括号，如 \sum_{i=1}^{k}(q_i)。允许改用未占用的哑指标。ALGEBRA 可检查线性拆分、常量提取、平移、首尾项与望远镜求和。
- SUBST 在同范围方程族之间代入，或在相同上下限的求和体内代入。AT from=A at=k 取末项，另可选 0、1，须保证在范围内。
- CHAIN range=1..k from=Link end=End 要求目标左右差 G 的末项 G(k) 对应 End，相邻差 G(i−1)−G(i) 对应 Link。首尾必须齐全。
- 符号模式只支持多项式与正整数分母。不得使用普通模式专有的 DEFINE、DIFF、TRUNCATE、任意函数或多依据结构替换。遇到变量分母时先说明限制，不能擅自清除分母。

## 5. 分段、流向和合并

分段条件用已声明的连续量与 0 比较，或二值量与 0、1 比较。每条等式最多一个 cases。各行条件必须互斥、可达并覆盖允许的状态，尤其要检查零点。多个条件用英文逗号或 \land 连接。示例为一个普通模式恒等式，前提是 Q 已声明。

~~~text
<!-- fcheck: id=Sign rule=ALGEBRA -->
$$
\operatorname{sgn}(Q)=\begin{cases}
1,&Q>0\\
0,&Q=0\\
-1,&Q<0
\end{cases}
$$
~~~

- SPLIT 的数学块列出要展开的变量，如 Q,q_i。正、零、负分别用 1、0、-1 表示状态。连续量本身不会被替换为正负一。
- CASE when=Q:-1 from=A 在指定分支核验。多个条件写 when=Q:-1,x:0。默认 via=ALGEBRA，可选 ADD、SUB、SUBST。全局工况还可在符号模式下使用 SUM、PROD、AT、CHAIN。
- MERGE over=all from=Neg,Zero,Pos 提交统一等式。每个工况必须命中恰好一条依据，待核验的残差需与该依据一致或相反。只合并一个变量时写 over=Q。合并后引用统一标签，不能再引用已释放的局部结论。
- 各段方向不同，用 CASE when=q_i:1 range=1..k 等分别核验当前项，然后 MERGE over=q_i range=1..k 合并成带 \sgn(q_i) 的方程族，再 SUM。不能把 \sgn(q_i) 提到求和号外。全局 \sgn(Q) 与各段局部符号不同。

## 6. 可直接运行的交付示例

以下两段分别复制到同一目录。第一份在条件文件中给出两条输入关系。第二份只替换和展开，不增加新前提。

### conditions.md

~~~markdown
# 输入条件

所有量均无量纲。

<!-- fcheck: id=Dx rule=DECLARE dim=1 -->
$$
x
$$
<!-- fcheck: id=Dy rule=DECLARE dim=1 -->
$$
y
$$
<!-- fcheck: id=Dz rule=DECLARE dim=1 -->
$$
z
$$
<!-- fcheck: id=A rule=AXIOM -->
$$
x=y^2+y
$$
<!-- fcheck: id=B rule=AXIOM -->
$$
y=z+1
$$
~~~

### proof.md

~~~markdown
# 推导

将 B 代入 A 中所有 y。

<!-- fcheck: id=S rule=SUBST from=A using=B -->
$$
x=(z+1)^2+(z+1)
$$

展开并合并同类项。

<!-- fcheck: id=Result rule=ALGEBRA from=S -->
$$
x=z^2+3z+2
$$
~~~

## 7. 返回前自查

- 所有符号先声明、量纲一致、标签唯一、引用方向正确，原始条件与新添假设分开说明。
- 所有大公式均有指令。没有把未证关系标成公理、把定义当定理或通过缩小定义域绕过问题。
- 零值、边界、空和、分母和分支作用域已核对。没有把浮点试算当成证明。
- 严格渐近误差、积分、任意不等式、任意表达式上下界、一般递推或不受支持的语法单独列为“未核验”，不要创造指令。
- 若用户可运行命令，请提供 fcheck check proof.md --json。执行失败时保留原始日志和两份输入，便于复核。

## 纯文本推导与 Markdown 导出

运行 `fcheck check examples/plain/proof.fcheck` 试用 [条件](../examples/plain/conditions.fcheck) 和 [推导](../examples/plain/proof.fcheck)。这是借鉴 Lean 写法的独立格式，使用同一个 Rust 内核，无需安装 Lean。每行写一条公式，沿用现有公式语法和规则。整行注释以 `--` 开头。

~~~text
-- 代入总压降，再整理得到出口压力。
Step1 : p-q=2*h := by SUBST from=Balance using=Loss
Step2 : q=p-2*h := by ALGEBRA from=Step1
~~~

通过后，每份 `.fcheck` 输入在原目录生成同名 `.md`，可重新核验。保留首行生成标记的文件会被更新，手工编辑前请删除标记或另存。遇到无标记文件会停止导出。核验失败时旧文件保持原样。只读目录或 CI 请加 `--no-export`。JSON 的 `markdown` 列出导出路径，行号仍指源文件。标准输入按 Markdown 读取。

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
