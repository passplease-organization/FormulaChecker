# 底部与侧孔示例

流量以流出为正。底孔面积小于完整截面积是经验模型的适用条件，程序只检查非零条件和所给方程的推导。

<!-- fcheck: id=D1 rule=DECLARE dim=L^3T^-1 -->
$$
Q_1
$$
<!-- fcheck: id=D2 rule=DECLARE dim=L^3T^-1 -->
$$
Q_2
$$
<!-- fcheck: id=D3 rule=DECLARE dim=L^3T^-1 -->
$$
Q
$$
<!-- fcheck: id=D4 rule=DECLARE dim=L^3T^-1 -->
$$
Q_s
$$
<!-- fcheck: id=D5 rule=DECLARE dim=L^2 -->
$$
S
$$
<!-- fcheck: id=D6 rule=DECLARE dim=L^2 -->
$$
A_2
$$
<!-- fcheck: id=N1 rule=NONZERO -->
$$
S\ne 0
$$
<!-- fcheck: id=N2 rule=NONZERO -->
$$
A_2\ne 0
$$
<!-- fcheck: id=D7 rule=DECLARE dim=L^2T^-2 kind=derived -->
$$
h_2
$$
<!-- fcheck: id=D8 rule=DECLARE dim=L^2T^-2 -->
$$
h_1
$$

底部支路用 P 表示棒端共同压力比能与高程项之和，E 为各端口总比能。

<!-- fcheck: id=D9 rule=DECLARE dim=L^2T^-2 -->
$$
P
$$
<!-- fcheck: id=D10 rule=DECLARE dim=L^2T^-2 -->
$$
E_1
$$
<!-- fcheck: id=D11 rule=DECLARE dim=L^2T^-2 -->
$$
E_2
$$
<!-- fcheck: id=D12 rule=DECLARE dim=L^2T^-2 -->
$$
H
$$

H 表示下支路带方向的损失，零流量处规定为零。

<!-- fcheck: id=Path rule=AXIOM -->
$$
\begin{aligned}
P+\frac{Q_1^2}{2S^2}&=E_1+\operatorname{sgn}(Q_1) h_1\\
P+\frac{Q_2^2}{2S^2}&=E_2+H
\end{aligned}
$$
<!-- fcheck: id=Loss rule=AXIOM -->
$$
H=\begin{cases}
\frac{1}{2}*(1-\frac{A_2}{S})*\frac{Q_2^2}{2A_2^2}, & Q_2>0\\
0, & Q_2=0\\
-(1-\frac{A_2}{S})^2*\frac{Q_2^2}{2A_2^2}, & Q_2<0
\end{cases}
$$

侧孔几何占据量按上端、侧孔、下端排列。

<!-- fcheck: id=G1 rule=DECLARE dim=1 kind=binary -->
$$
\Delta_{A1}
$$
<!-- fcheck: id=G2 rule=DECLARE dim=1 kind=binary -->
$$
\Delta_{As}
$$
<!-- fcheck: id=G3 rule=DECLARE dim=1 kind=binary -->
$$
\Delta_{A2}
$$
<!-- fcheck: id=Order rule=ORDER -->
$$
\Delta_{A1}\geq\Delta_{As}\geq\Delta_{A2}
$$
