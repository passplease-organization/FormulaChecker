# 底部消元和侧孔几何

定义无符号损失。经验系数由条件文件给出，下面核对两种写法是否一致。

<!-- fcheck: id=Magnitude rule=DEFINE -->
$$
h_2\overset{\mathrm{def}}{=}\begin{cases}
\frac{1}{2}*(1-\frac{A_2}{S})*\frac{Q_2^2}{2A_2^2}, & Q_2>0\\
(1-\frac{A_2}{S})^2*\frac{Q_2^2}{2A_2^2}, & Q_2<0\\
0, & Q_2=0
\end{cases}
$$

单独核验无符号损失在零流量处的值，避免乘以零后漏检。非零时以带方向的经验式乘流向符号恢复损失。

<!-- fcheck: id=CheckMagnitude rule=ALGEBRA from=Magnitude -->
$$
h_2=\begin{cases}
\operatorname{sgn}(Q_2)*\frac{1}{2}*(1-\frac{A_2}{S})*\frac{Q_2^2}{2A_2^2}, & Q_2>0\\
-\operatorname{sgn}(Q_2)*(1-\frac{A_2}{S})^2*\frac{Q_2^2}{2A_2^2}, & Q_2<0\\
0, & Q_2=0
\end{cases}
$$

将下支路减去上支路，消去共同棒端项。

<!-- fcheck: id=Balance rule=SUB from=Path_2,Path_1 -->
$$
E_1+\operatorname{sgn}(Q_1) h_1+\frac{Q_2^2-Q_1^2}{2S^2}=E_2+H
$$

将带符号损失展开，再核验符号函数与分段公式的组合。

<!-- fcheck: id=Expand rule=SUBST from=Balance using=Loss -->
$$
E_1+\operatorname{sgn}(Q_1) h_1+\frac{Q_2^2-Q_1^2}{2S^2}=E_2+\begin{cases}
\frac{1}{2}*(1-\frac{A_2}{S})*\frac{Q_2^2}{2A_2^2}, & Q_2>0\\
0, & Q_2=0\\
-(1-\frac{A_2}{S})^2*\frac{Q_2^2}{2A_2^2}, & Q_2<0
\end{cases}
$$
<!-- fcheck: id=Signed rule=ALGEBRA from=Expand -->
$$
E_1+\operatorname{sgn}(Q_1) h_1+\frac{Q_2^2-Q_1^2}{2S^2}=E_2+\operatorname{sgn}(Q_2)*\begin{cases}
\frac{1}{2}*(1-\frac{A_2}{S})*\frac{Q_2^2}{2A_2^2}, & Q_2>0\\
(1-\frac{A_2}{S})^2*\frac{Q_2^2}{2A_2^2}, & Q_2<0\\
0, & Q_2=0
\end{cases}
$$

侧孔局部净流量之和等于模块连续方程残差，按二值几何顺序自动枚举。

<!-- fcheck: id=Side rule=ALGEBRA -->
$$
(Q_1-\Delta_{A1}*(1-\Delta_{As})*Q)+(Q_2-\Delta_{As}*(1-\Delta_{A2})*Q)+Q_s
=Q_1+Q_2+Q_s-\Delta_{A1}*(1-\Delta_{A2})*Q
$$
