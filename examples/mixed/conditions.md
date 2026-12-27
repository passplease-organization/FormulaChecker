# 任意 k 段的方向与接口示例

这是核验分段、消元与符号求和的数学算例。相邻接口的比能差模型由下文给定，不作为三通损失的经验结论。Q 为全局参考流量，q 为每段独立的局部流量。两者不要求同号。E 为接口比能，h、w 为给定的比能修正幅值。

<!-- fcheck: id=Count rule=PARAM -->
$$
k
$$
<!-- fcheck: id=Global rule=DECLARE dim=L^3T^-1 -->
$$
Q
$$
<!-- fcheck: id=Flow rule=ARRAY start=1 dim=L^3T^-1 -->
$$
q
$$
<!-- fcheck: id=Interface rule=ARRAY start=0 dim=L^2T^-2 -->
$$
E
$$
<!-- fcheck: id=LocalLoss rule=ARRAY start=1 dim=L^2T^-2 -->
$$
h
$$
<!-- fcheck: id=CommonLoss rule=ARRAY start=1 dim=L^2T^-2 -->
$$
w
$$

第 i 段的局部项按本段流向选取。公共项按全局流量的方向选取。

<!-- fcheck: id=Path rule=AXIOM range=1..k -->
$$
E_{i-1}-E_i-\operatorname{sgn}(Q)*w_i=
\begin{cases}
 h_i,&q_i>0\\
 0,&q_i=0\\
 -h_i,&q_i<0
\end{cases}
$$
