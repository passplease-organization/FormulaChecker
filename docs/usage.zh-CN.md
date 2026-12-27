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

默认从推导文档旁读取唯一的 conditions.md。也可以指定一个其他条件文件。人和 AI 都可以改条件。核验时只读文件，报告逐条展示条件。退出码 0 表示通过，1 表示核验未通过，2 表示输入错误。命令行输入 - 代表从标准输入读取推导。

## 文档约定

参考 [条件](../examples/basic/conditions.md) 和 [推导](../examples/basic/proof.md)。每个独立成行的双美元符号块只放一个声明或等式。前面紧接一行 HTML 注释，参数之间用空格隔开。标签以英文字母开头且全局唯一。正文和行内数学没有证明效力。围栏代码块只作为示例，忽略其中内容。仅支持这种受限 Markdown，不能检查其他渲染器显示的所有数学内容。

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
- MERGE over=q_i range=1..k from=Back,Still,Forward 要求每个局部分支都能推出提交的同一方程族。用 \sgn(q_i) 表示各项自己的方向。合并完成才能对这条关系执行 SUM、AT、CHAIN。未合并的逐孔条件不能跨指标引用。
- CASE when=Q:-1 via=SUM from=Local 可以在全局分支中求和。全局轴也支持 AT、CHAIN、ADD、SUB、SUBST 和 ALGEBRA。MERGE over=all 后引用含全局符号函数的公式，会自动重新展开所需状态。
- \sgn(Q) 可以移出求和，\sgn(q_i) 在和内保留为带指标的因子。对没有展开的带指标符号函数，内核只做形式代数，不自动猜测符号恒等式。
- PARAM 文档沿用符号表达式的限制，标量、数组名均为单字母。允许 binary、enum、ORDER 和单个标量的 NONZERO。这里的混用指动态分支与方程族核验，未加入分段求导、带变量分母、任意区间划分或嵌套求和。cases 每条等式最多一个。


## 资源限制

解析器最多递归 96 层，解析出的表达式树深度最多为 128。单个整数最多 4300 位，量纲指数按有符号 64 位整数检查。普通模式的 ADD、SUB 每步最多使用 128 条依据，结构替换限制为 128 层、每轮 50000 个节点。单次多项式乘法最多展开 50000 对项，单项次数最多 256。超出资源限制会返回 RESOURCE_LIMIT，退出码为 1。
