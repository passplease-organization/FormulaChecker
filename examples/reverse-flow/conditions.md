# 倒流核验条件

各模块同名量按章节独立理解。底部用原支路作为输入。侧孔算例单独用带下标的压力和能量。全收缩段仅比对恒等式，不引用其他模块方程。

## 符号与非零条件

$B$ 为收缩面积，$L$ 为探入长度，$u,v,w$ 分别是收缩段上下突变及棒端损失，$h_1,h_2$ 为底部两支路损失。

<!-- fcheck: id=D3 rule=DECLARE dim=L^2 -->
$$
S
$$

<!-- fcheck: id=D4 rule=DECLARE dim=L^2 -->
$$
A
$$

<!-- fcheck: id=D5 rule=DECLARE dim=L^2 -->
$$
A_2
$$

<!-- fcheck: id=D6 rule=DECLARE dim=L^2 -->
$$
A_s
$$

<!-- fcheck: id=D7 rule=DECLARE dim=L^2 -->
$$
B
$$

<!-- fcheck: id=D8 rule=DECLARE dim=L -->
$$
H
$$

<!-- fcheck: id=D9 rule=DECLARE dim=L -->
$$
L
$$

<!-- fcheck: id=D10 rule=DECLARE dim=L -->
$$
H_1
$$

<!-- fcheck: id=D11 rule=DECLARE dim=L -->
$$
H_2
$$

<!-- fcheck: id=D12 rule=DECLARE dim=LT^-2 -->
$$
g
$$

<!-- fcheck: id=D13 rule=DECLARE dim=ML^-1T^-2 -->
$$
p
$$

<!-- fcheck: id=D14 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_1
$$

<!-- fcheck: id=D15 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_2
$$

<!-- fcheck: id=D16 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_s
$$

<!-- fcheck: id=D17 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_a
$$

<!-- fcheck: id=D18 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_b
$$

<!-- fcheck: id=D19 rule=DECLARE dim=ML^-1T^-2 -->
$$
p_c
$$

<!-- fcheck: id=D20 rule=DECLARE dim=ML^-3 -->
$$
\rho
$$

<!-- fcheck: id=D21 rule=DECLARE dim=L^3T^-1 -->
$$
Q
$$

<!-- fcheck: id=D22 rule=DECLARE dim=L^3T^-1 -->
$$
Q_1
$$

<!-- fcheck: id=D23 rule=DECLARE dim=L^3T^-1 -->
$$
Q_2
$$

<!-- fcheck: id=D24 rule=DECLARE dim=L^3T^-1 -->
$$
Q_s
$$

<!-- fcheck: id=D25 rule=DECLARE dim=L^3T^-1 -->
$$
R
$$

<!-- fcheck: id=D26 rule=DECLARE dim=1 -->
$$
s_1
$$

<!-- fcheck: id=D27 rule=DECLARE dim=1 -->
$$
s_2
$$

<!-- fcheck: id=D28 rule=DECLARE dim=L^2T^-2 -->
$$
h_1
$$

<!-- fcheck: id=D29 rule=DECLARE dim=L^2T^-2 -->
$$
h_2
$$

<!-- fcheck: id=D30 rule=DECLARE dim=L^2T^-2 -->
$$
u
$$

<!-- fcheck: id=D31 rule=DECLARE dim=L^2T^-2 -->
$$
v
$$

<!-- fcheck: id=D32 rule=DECLARE dim=L^2T^-2 -->
$$
w
$$

<!-- fcheck: id=D33 rule=DECLARE dim=L^2T^-2 -->
$$
E_a
$$

<!-- fcheck: id=D34 rule=DECLARE dim=L^2T^-2 -->
$$
E_b
$$

<!-- fcheck: id=D35 rule=DECLARE dim=L^2T^-2 -->
$$
E_s
$$

<!-- fcheck: id=D36 rule=DECLARE dim=L^2T^-2 -->
$$
E_d
$$

<!-- fcheck: id=D37 rule=DECLARE dim=L^2T^-2 -->
$$
E_u
$$

<!-- fcheck: id=D38 rule=DECLARE dim=L^2T^-2 -->
$$
E_1
$$

<!-- fcheck: id=D39 rule=DECLARE dim=L^2T^-2 -->
$$
E_2
$$

<!-- fcheck: id=D40 rule=DECLARE dim=L^2T^-2 -->
$$
h_a
$$

<!-- fcheck: id=D41 rule=DECLARE dim=L^2T^-2 -->
$$
h_b
$$

<!-- fcheck: id=D42 rule=DECLARE dim=L^2T^-2 -->
$$
h_c
$$

<!-- fcheck: id=N0 rule=NONZERO -->
$$
\rho\ne 0
$$

<!-- fcheck: id=N1 rule=NONZERO -->
$$
S\ne 0
$$

<!-- fcheck: id=N2 rule=NONZERO -->
$$
A_2\ne 0
$$

<!-- fcheck: id=N3 rule=NONZERO -->
$$
A_s\ne 0
$$

<!-- fcheck: id=N4 rule=NONZERO -->
$$
S-A\ne 0
$$

<!-- fcheck: id=N5 rule=NONZERO -->
$$
B\ne 0
$$

## 底部探入工况的两条支路关系

<!-- fcheck: id=Top rule=AXIOM -->
$$
\frac{p}{\rho}+\frac{Q_1^2}{2S^2}+g*(H-L)=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1
$$

<!-- fcheck: id=Bot rule=AXIOM -->
$$
\frac{p}{\rho}+\frac{Q_2^2}{2S^2}+g*(H-L)=\frac{p_2}{\rho}+\frac{Q_2^2}{2A_2^2}+s_2 h_2
$$

## 侧孔流入算例

$p_a,p_b,p_c$ 为本例上端、下端、棒端压力。$E_a,E_b$ 为三通上下局部能量，$E_d,E_u$ 为棒端下、上支路能量。$R$ 代表向下净流量。$h_a,h_b,h_c$ 为两条三通路径及棒端损失。

<!-- fcheck: id=Ta rule=AXIOM -->
$$
E_s=E_a+h_a
$$

<!-- fcheck: id=Tb rule=AXIOM -->
$$
E_s=E_b+h_b
$$

<!-- fcheck: id=Tc rule=AXIOM -->
$$
E_u=E_1+h_c
$$

<!-- fcheck: id=Linka rule=AXIOM -->
$$
E_a=E_d
$$

<!-- fcheck: id=Linkb rule=AXIOM -->
$$
E_b=E_2
$$

<!-- fcheck: id=Energys rule=AXIOM -->
$$
E_s=\frac{p_s}{\rho}+\frac{Q_s^2}{2A_s^2}+g H_2
$$

<!-- fcheck: id=Energyd rule=AXIOM -->
$$
E_d=\frac{p_c}{\rho}+\frac{R^2}{2S^2}+g*(H_1+H_2-L)
$$

<!-- fcheck: id=Energyu rule=AXIOM -->
$$
E_u=\frac{p_c}{\rho}+\frac{(Q-R)^2}{2S^2}+g*(H_1+H_2-L)
$$

<!-- fcheck: id=Energy1 rule=AXIOM -->
$$
E_1=\frac{p_a}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g*(H_1+H_2)
$$

<!-- fcheck: id=Energy2 rule=AXIOM -->
$$
E_2=\frac{p_b}{\rho}+\frac{Q_2^2}{2S^2}
$$
