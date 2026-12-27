# 倒流推导核验

将符号函数简记为 $s_1,s_2$，对应两端流量的符号。分支选择由人工转写。

## 一、底部探入后消去棒端压力

从上支路解出压力项，替换下支路中的相同结构，最后移项。

<!-- fcheck: id=B1 rule=ALGEBRA from=Top -->
$$
\frac{p}{\rho}=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1-\frac{Q_1^2}{2S^2}-g*(H-L)
$$

<!-- fcheck: id=B2 rule=SUBST from=Bot using=B1 -->
$$
\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1-\frac{Q_1^2}{2S^2}-g*(H-L)+\frac{Q_2^2}{2S^2}+g*(H-L)=\frac{p_2}{\rho}+\frac{Q_2^2}{2A_2^2}+s_2 h_2
$$

<!-- fcheck: id=B3 rule=ALGEBRA from=B2 -->
$$
\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1+\frac{Q_2^2-Q_1^2}{2S^2}=\frac{p_2}{\rho}+\frac{Q_2^2}{2A_2^2}+s_2 h_2
$$

## 二、侧孔局部连续性

按上端、侧孔、下端的占据状态展开。左侧是三个局部流量之和，右侧是模块连续方程左减右。

<!-- fcheck: id=S000 rule=ALGEBRA -->
$$
(Q_1-0*(1-0)*Q)+(Q_2-0*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-0*(1-0)*Q
$$

<!-- fcheck: id=S100 rule=ALGEBRA -->
$$
(Q_1+1*(1-0)*Q)+(Q_2-0*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-0)*Q
$$

<!-- fcheck: id=S110 rule=ALGEBRA -->
$$
(Q_1-1*(1-1)*Q)+(Q_2-1*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-0)*Q
$$

<!-- fcheck: id=S111 rule=ALGEBRA -->
$$
(Q_1-1*(1-1)*Q)+(Q_2-1*(1-1)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-1)*Q
$$

## 三、全收缩段

先核验流量平方，再核验下支路残差减上支路残差等于统一方程残差。这里 $H$ 表示模块高度。

<!-- fcheck: id=F0 rule=ALGEBRA -->
$$
((1-0)*Q_2-0*Q_1)^2=(1-0)*Q_2^2+0*Q_1^2
$$

<!-- fcheck: id=F1 rule=ALGEBRA -->
$$
((1-1)*Q_2-1*Q_1)^2=(1-1)*Q_2^2+1*Q_1^2
$$

### 棒端在模块内，两个突变截面占据状态为 00

完整面积取 S。已过截面的向下流量符号取 $-s_1$，未过截面取 $s_2$。

<!-- fcheck: id=R00 rule=ALGEBRA -->
$$
(\frac{p}{\rho}+\frac{Q_2^2}{2S^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-0)*u+(1-0)*v)))-
(\frac{p}{\rho}+\frac{Q_1^2}{2S^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+0*u+0*v)))
=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2S^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(s_2 u+s_2 v))
$$

### 棒端在模块内，两个突变截面占据状态为 10

完整面积取 B。已过截面的向下流量符号取 $-s_1$，未过截面取 $s_2$。

<!-- fcheck: id=R10 rule=ALGEBRA -->
$$
(\frac{p}{\rho}+\frac{Q_2^2}{2B^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-1)*u+(1-0)*v)))-
(\frac{p}{\rho}+\frac{Q_1^2}{2B^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+1*u+0*v)))
=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2B^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(-s_1 u+s_2 v))
$$

### 棒端在模块内，两个突变截面占据状态为 11

完整面积取 S。已过截面的向下流量符号取 $-s_1$，未过截面取 $s_2$。

<!-- fcheck: id=R11 rule=ALGEBRA -->
$$
(\frac{p}{\rho}+\frac{Q_2^2}{2S^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-1)*u+(1-1)*v)))-
(\frac{p}{\rho}+\frac{Q_1^2}{2S^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+1*u+1*v)))
=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2S^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(-s_1 u-s_1 v))
$$

## 四、倒流示例

按同一单位依次核对总连续性、向下流量、向上流量、三通上端及三通平衡。

<!-- fcheck: id=V0 rule=ALGEBRA -->
$$
6+1-3=4
$$

<!-- fcheck: id=V1 rule=ALGEBRA -->
$$
1+(-3)=-2
$$

<!-- fcheck: id=V2 rule=ALGEBRA -->
$$
4-(-2)=6
$$

<!-- fcheck: id=V3 rule=ALGEBRA -->
$$
6-4=2
$$

<!-- fcheck: id=V4 rule=ALGEBRA -->
$$
2+1-3=0
$$

## 五、侧孔流入、上下流出时的三条能量式

先代入几何连接，再展开能量项。最后一式消去共同高程。

<!-- fcheck: id=T1 rule=SUBST from=Ta using=Linka -->
$$
E_s=E_d+h_a
$$

<!-- fcheck: id=T2 rule=SUBST from=Tb using=Linkb -->
$$
E_s=E_2+h_b
$$

<!-- fcheck: id=T3 rule=SUBST from=T1 using=Energys,Energyd -->
$$
\frac{p_s}{\rho}+\frac{Q_s^2}{2A_s^2}+g H_2=\frac{p_c}{\rho}+\frac{R^2}{2S^2}+g*(H_1+H_2-L)+h_a
$$

<!-- fcheck: id=T4 rule=SUBST from=T2 using=Energys,Energy2 -->
$$
\frac{p_s}{\rho}+\frac{Q_s^2}{2A_s^2}+g H_2=\frac{p_b}{\rho}+\frac{Q_2^2}{2S^2}+h_b
$$

<!-- fcheck: id=T5 rule=SUBST from=Tc using=Energyu,Energy1 -->
$$
\frac{p_c}{\rho}+\frac{(Q-R)^2}{2S^2}+g*(H_1+H_2-L)=\frac{p_a}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g*(H_1+H_2)+h_c
$$

<!-- fcheck: id=T6 rule=ALGEBRA from=T5 -->
$$
\frac{p_c}{\rho}+\frac{(Q-R)^2}{2S^2}=\frac{p_a}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+h_c
$$
