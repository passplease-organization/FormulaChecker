# 6 孔子结构输入

符号映射与适用范围见上级目录说明。编号从上到下。

<!-- fcheck: id=D2 rule=DECLARE dim=1 kind=binary -->
$$
d_{1}
$$

<!-- fcheck: id=D3 rule=DECLARE dim=1 kind=binary -->
$$
d_{2}
$$

<!-- fcheck: id=D4 rule=DECLARE dim=1 kind=binary -->
$$
d_{3}
$$

<!-- fcheck: id=D5 rule=DECLARE dim=1 kind=binary -->
$$
d_{4}
$$

<!-- fcheck: id=D6 rule=DECLARE dim=1 kind=binary -->
$$
d_{5}
$$

<!-- fcheck: id=D7 rule=DECLARE dim=1 kind=binary -->
$$
d_{6}
$$

<!-- fcheck: id=D8 rule=DECLARE dim=1 kind=binary -->
$$
d_{7}
$$

<!-- fcheck: id=D9 rule=DECLARE dim=1 kind=binary -->
$$
d_{8}
$$

<!-- fcheck: id=D10 rule=DECLARE dim=1 kind=binary -->
$$
d_{9}
$$

<!-- fcheck: id=D11 rule=DECLARE dim=1 kind=binary -->
$$
d_{10}
$$

<!-- fcheck: id=D12 rule=DECLARE dim=1 kind=binary -->
$$
d_{11}
$$

<!-- fcheck: id=D13 rule=DECLARE dim=1 kind=binary -->
$$
d_{12}
$$

<!-- fcheck: id=D14 rule=DECLARE dim=L^2T^-2 -->
$$
E_{0}
$$

<!-- fcheck: id=D15 rule=DECLARE dim=L^2T^-2 -->
$$
E_{1}
$$

<!-- fcheck: id=D16 rule=DECLARE dim=L^2T^-2 -->
$$
E_{2}
$$

<!-- fcheck: id=D17 rule=DECLARE dim=L^2T^-2 -->
$$
E_{3}
$$

<!-- fcheck: id=D18 rule=DECLARE dim=L^2T^-2 -->
$$
E_{4}
$$

<!-- fcheck: id=D19 rule=DECLARE dim=L^2T^-2 -->
$$
E_{5}
$$

<!-- fcheck: id=D20 rule=DECLARE dim=L^2T^-2 -->
$$
E_{6}
$$

<!-- fcheck: id=D21 rule=DECLARE dim=L^2T^-2 -->
$$
X_{1}
$$

<!-- fcheck: id=D22 rule=DECLARE dim=L^2T^-2 -->
$$
X_{2}
$$

<!-- fcheck: id=D23 rule=DECLARE dim=L^2T^-2 -->
$$
X_{3}
$$

<!-- fcheck: id=D24 rule=DECLARE dim=L^2T^-2 -->
$$
X_{4}
$$

<!-- fcheck: id=D25 rule=DECLARE dim=L^2T^-2 -->
$$
X_{5}
$$

<!-- fcheck: id=D26 rule=DECLARE dim=L^2T^-2 -->
$$
X_{6}
$$

<!-- fcheck: id=D27 rule=DECLARE dim=L^2T^-2 -->
$$
P
$$

<!-- fcheck: id=D28 rule=DECLARE dim=L^2T^-2 -->
$$
Y
$$

<!-- fcheck: id=D29 rule=DECLARE dim=L^2T^-2 -->
$$
J
$$

<!-- fcheck: id=D30 rule=DECLARE dim=L^2T^-2 -->
$$
U
$$

<!-- fcheck: id=D31 rule=DECLARE dim=L^2T^-2 -->
$$
V
$$

<!-- fcheck: id=D32 rule=DECLARE dim=L^2T^-2 -->
$$
h
$$

<!-- fcheck: id=D33 rule=DECLARE dim=L^3T^-1 -->
$$
F_{0}
$$

<!-- fcheck: id=D34 rule=DECLARE dim=L^3T^-1 -->
$$
F_{1}
$$

<!-- fcheck: id=D35 rule=DECLARE dim=L^3T^-1 -->
$$
F_{2}
$$

<!-- fcheck: id=D36 rule=DECLARE dim=L^3T^-1 -->
$$
F_{3}
$$

<!-- fcheck: id=D37 rule=DECLARE dim=L^3T^-1 -->
$$
F_{4}
$$

<!-- fcheck: id=D38 rule=DECLARE dim=L^3T^-1 -->
$$
F_{5}
$$

<!-- fcheck: id=D39 rule=DECLARE dim=L^3T^-1 -->
$$
F_{6}
$$

<!-- fcheck: id=D40 rule=DECLARE dim=L^3T^-1 -->
$$
q_{1}
$$

<!-- fcheck: id=D41 rule=DECLARE dim=L^3T^-1 -->
$$
q_{2}
$$

<!-- fcheck: id=D42 rule=DECLARE dim=L^3T^-1 -->
$$
q_{3}
$$

<!-- fcheck: id=D43 rule=DECLARE dim=L^3T^-1 -->
$$
q_{4}
$$

<!-- fcheck: id=D44 rule=DECLARE dim=L^3T^-1 -->
$$
q_{5}
$$

<!-- fcheck: id=D45 rule=DECLARE dim=L^3T^-1 -->
$$
q_{6}
$$

<!-- fcheck: id=D46 rule=DECLARE dim=L^3T^-1 -->
$$
Q
$$

<!-- fcheck: id=D47 rule=DECLARE dim=L^3T^-1 -->
$$
R
$$

<!-- fcheck: id=D48 rule=DECLARE dim=L^3T^-1 -->
$$
B
$$

<!-- fcheck: id=D49 rule=DECLARE dim=L^2 -->
$$
S
$$

<!-- fcheck: id=N rule=NONZERO -->
$$
S\ne 0
$$

<!-- fcheck: id=Order rule=ORDER -->
$$
d_{1}\geq d_{2}\geq d_{3}\geq d_{4}\geq d_{5}\geq d_{6}\geq d_{7}\geq d_{8}\geq d_{9}\geq d_{10}\geq d_{11}\geq d_{12}
$$

<!-- fcheck: id=Down rule=AXIOM -->
$$
U=\frac{R^2}{2S^2}
$$

<!-- fcheck: id=Up rule=AXIOM -->
$$
V=\frac{(Q-R)^2}{2S^2}
$$

<!-- fcheck: id=Jump rule=AXIOM -->
$$
J=U-V+h
$$

## 侧孔下支路、上支路与局部连续方程

<!-- fcheck: id=L1 rule=AXIOM -->
$$
X_{1}+d_{1}*(1-d_{2})*J=E_{1}
$$

<!-- fcheck: id=T1 rule=AXIOM -->
$$
X_{1}=E_{0}+1*(1-d_{1})*J
$$

<!-- fcheck: id=C1 rule=AXIOM -->
$$
-F_{0}+F_{1}+q_{1}=1*(1-d_{2})*Q
$$

<!-- fcheck: id=L2 rule=AXIOM -->
$$
X_{2}+d_{3}*(1-d_{4})*J=E_{2}
$$

<!-- fcheck: id=T2 rule=AXIOM -->
$$
X_{2}=E_{1}+d_{2}*(1-d_{3})*J
$$

<!-- fcheck: id=C2 rule=AXIOM -->
$$
-F_{1}+F_{2}+q_{2}=d_{2}*(1-d_{4})*Q
$$

<!-- fcheck: id=L3 rule=AXIOM -->
$$
X_{3}+d_{5}*(1-d_{6})*J=E_{3}
$$

<!-- fcheck: id=T3 rule=AXIOM -->
$$
X_{3}=E_{2}+d_{4}*(1-d_{5})*J
$$

<!-- fcheck: id=C3 rule=AXIOM -->
$$
-F_{2}+F_{3}+q_{3}=d_{4}*(1-d_{6})*Q
$$

<!-- fcheck: id=L4 rule=AXIOM -->
$$
X_{4}+d_{7}*(1-d_{8})*J=E_{4}
$$

<!-- fcheck: id=T4 rule=AXIOM -->
$$
X_{4}=E_{3}+d_{6}*(1-d_{7})*J
$$

<!-- fcheck: id=C4 rule=AXIOM -->
$$
-F_{3}+F_{4}+q_{4}=d_{6}*(1-d_{8})*Q
$$

<!-- fcheck: id=L5 rule=AXIOM -->
$$
X_{5}+d_{9}*(1-d_{10})*J=E_{5}
$$

<!-- fcheck: id=T5 rule=AXIOM -->
$$
X_{5}=E_{4}+d_{8}*(1-d_{9})*J
$$

<!-- fcheck: id=C5 rule=AXIOM -->
$$
-F_{4}+F_{5}+q_{5}=d_{8}*(1-d_{10})*Q
$$

<!-- fcheck: id=L6 rule=AXIOM -->
$$
X_{6}+d_{11}*(1-d_{12})*J=E_{6}
$$

<!-- fcheck: id=T6 rule=AXIOM -->
$$
X_{6}=E_{5}+d_{10}*(1-d_{11})*J
$$

<!-- fcheck: id=C6 rule=AXIOM -->
$$
-F_{5}+F_{6}+q_{6}=d_{10}*(1-d_{12})*Q
$$

## 底部与棒端所在段的局部压力关系

<!-- fcheck: id=End rule=AXIOM -->
$$
E_{6}+d_{12}*J=Y
$$

<!-- fcheck: id=Tail rule=AXIOM -->
$$
-F_{6}+B=d_{12}*Q
$$

<!-- fcheck: id=Rod rule=AXIOM -->
$$
P=\begin{cases}
E_{1} & d_{2}=0\\
E_{2} & d_{4}=0,d_{2}=1\\
E_{3} & d_{6}=0,d_{4}=1\\
E_{4} & d_{8}=0,d_{6}=1\\
E_{5} & d_{10}=0,d_{8}=1\\
E_{6} & d_{12}=0,d_{10}=1\\
Y & d_{12}=1
\end{cases}
$$

<!-- fcheck: id=FlowName rule=AXIOM -->
$$
R=B+(1-d_{1})*q_{1}+(1-d_{3})*q_{2}+(1-d_{5})*q_{3}+(1-d_{7})*q_{4}+(1-d_{9})*q_{5}+(1-d_{11})*q_{6}
$$
