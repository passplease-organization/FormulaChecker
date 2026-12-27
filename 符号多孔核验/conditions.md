# 任意正整数 k 个侧孔子结构

第一条指令声明任意正整数。这里的 k 始终是符号。

<!-- fcheck: id=Count rule=PARAM -->
$$
k
$$

## 连续方程

从上至下，区段 i 夹在接口 i−1 和 i 之间。F 是接口向下流量，q 是侧孔向外流量，Q 是排量，T 是顶部向外流量，B 是底孔向外流量。d 为接口处的占据状态，只能取 0 或 1，且沿深度不增。

<!-- fcheck: id=Flow rule=ARRAY start=0 dim=L^3T^-1 -->
$$
F
$$
<!-- fcheck: id=Side rule=ARRAY start=1 dim=L^3T^-1 -->
$$
q
$$
<!-- fcheck: id=Flags rule=ARRAY start=0 dim=1 kind=descending_binary -->
$$
d
$$
<!-- fcheck: id=Source rule=DECLARE dim=L^3T^-1 -->
$$
Q
$$
<!-- fcheck: id=TopFlow rule=DECLARE dim=L^3T^-1 -->
$$
T
$$
<!-- fcheck: id=BottomFlow rule=DECLARE dim=L^3T^-1 -->
$$
B
$$
<!-- fcheck: id=Local rule=AXIOM range=1..k -->
$$
-F_{i-1}+F_i+q_i=d_{i-1}*(1-d_i)*Q
$$
<!-- fcheck: id=Tail rule=AXIOM -->
$$
-F_k+B=d_k Q
$$
<!-- fcheck: id=TopSign rule=AXIOM -->
$$
F_0=-T
$$
<!-- fcheck: id=Entered rule=AXIOM -->
$$
d_0=1
$$

## 能量方程

沿用上版多孔核验的共同工况和能量简写。E 是轴向接口比能，X 是计入局部损失的侧孔比能，J 是棒端修正比能，Y 是底孔比能。m 是孔轴线占据量。下文直接输入两个几何开关与占据差的关系，分别对应同段内棒端位于侧孔上方、下方。原始几何解释要求接口和侧孔自上至下连续被占据。

<!-- fcheck: id=Port rule=ARRAY start=0 dim=L^2T^-2 -->
$$
E
$$
<!-- fcheck: id=Outlet rule=ARRAY start=1 dim=L^2T^-2 -->
$$
X
$$
<!-- fcheck: id=Mid rule=ARRAY start=1 dim=1 kind=descending_binary -->
$$
m
$$
<!-- fcheck: id=Above rule=ARRAY start=1 dim=1 -->
$$
a
$$
<!-- fcheck: id=Below rule=ARRAY start=1 dim=1 -->
$$
b
$$
<!-- fcheck: id=Jump rule=DECLARE dim=L^2T^-2 -->
$$
J
$$
<!-- fcheck: id=EndEnergy rule=DECLARE dim=L^2T^-2 -->
$$
Y
$$
<!-- fcheck: id=UpFlag rule=AXIOM range=1..k -->
$$
a_i=d_{i-1}-m_i
$$
<!-- fcheck: id=DownFlag rule=AXIOM range=1..k -->
$$
b_i=m_i-d_i
$$
<!-- fcheck: id=Lower rule=AXIOM range=1..k -->
$$
X_i+b_i J=E_i
$$
<!-- fcheck: id=Upper rule=AXIOM range=1..k -->
$$
X_i=E_{i-1}+a_i J
$$
<!-- fcheck: id=End rule=AXIOM -->
$$
E_k+d_k J=Y
$$
