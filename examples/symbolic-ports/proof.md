# 任意 k 孔的接口消元

## 逐段流量与整体连续性

由二值单调性核对局部占据差。

<!-- fcheck: id=Binary rule=ALGEBRA range=1..k -->
$$
d_{i-1}*(1-d_i)=d_{i-1}-d_i
$$

<!-- fcheck: id=Linear rule=SUBST range=1..k from=Local using=Binary -->
$$
-F_{i-1}+F_i+q_i=(d_{i-1}-d_i)*Q
$$

<!-- fcheck: id=All rule=SUM from=Linear -->
$$
\sum_{i=1}^{k}(-F_{i-1}+F_i+q_i)
=Q*\sum_{i=1}^{k}(d_{i-1}-d_i)
$$

<!-- fcheck: id=Telescoped rule=ALGEBRA from=All -->
$$
-F_0+F_k+\sum_{i=1}^{k}(q_i)=(d_0-d_k)*Q
$$

<!-- fcheck: id=Closed rule=ADD from=Telescoped,Tail -->
$$
-F_0+B+\sum_{i=1}^{k}(q_i)=d_0 Q
$$

<!-- fcheck: id=Outward rule=SUBST from=Closed using=TopSign -->
$$
-(-T)+B+\sum_{i=1}^{k}(q_i)=d_0 Q
$$

<!-- fcheck: id=Entry rule=SUBST from=Outward using=Entered -->
$$
-(-T)+B+\sum_{i=1}^{k}(q_i)=1 Q
$$

<!-- fcheck: id=Continuity rule=ALGEBRA from=Entry -->
$$
T+B+\sum_{i=1}^{k}(q_i)=Q
$$

## 能量方程的逐段消元

<!-- fcheck: id=Geometry rule=ADD range=1..k from=UpFlag,DownFlag -->
$$
a_i+b_i=d_{i-1}-d_i
$$

<!-- fcheck: id=Difference rule=SUB range=1..k from=Lower,Upper -->
$$
E_{i-1}-E_i+(a_i+b_i)*J=0
$$

<!-- fcheck: id=Link rule=SUBST range=1..k from=Difference using=Geometry -->
$$
E_{i-1}-E_i+(d_{i-1}-d_i)*J=0
$$

<!-- fcheck: id=SumEnergy rule=SUM from=Link -->
$$
E_0-E_k+(d_0-d_k)*J=0
$$

<!-- fcheck: id=EndToEnd rule=ADD from=SumEnergy,End -->
$$
E_0+d_0 J=Y
$$
<!-- fcheck: id=EnteredEnergy rule=SUBST from=EndToEnd using=Entered -->
$$
E_0+1 J=Y
$$
<!-- fcheck: id=TopEnergy rule=ALGEBRA from=EnteredEnergy -->
$$
E_0+J=Y
$$

由第 k 段的下支路与底部能量式得到末孔关系。

<!-- fcheck: id=Last rule=AT from=Lower at=k -->
$$
X_k+b_k J=E_k
$$
<!-- fcheck: id=LastEnergy rule=ADD from=Last,End -->
$$
X_k+(b_k+d_k)*J=Y
$$

## 独立检查指标平移与边界项

<!-- fcheck: id=Shift rule=ALGEBRA -->
$$
\sum_{i=1}^{k}(F_{i-1})=\sum_{j=0}^{k-1}(F_j)
$$
<!-- fcheck: id=First rule=ALGEBRA -->
$$
\sum_{i=1}^{k}(q_i)=q_1+\sum_{i=2}^{k}(q_i)
$$
<!-- fcheck: id=SplitLast rule=ALGEBRA -->
$$
\sum_{i=1}^{k}(q_i)=\sum_{i=1}^{k-1}(q_i)+q_k
$$

## 任意第 i 孔

令差值为接口能量加占据修正再减底孔能量。末端差值为零，且任意相邻差值相同，因此从末端向上每个接口的差值均为零。

<!-- fcheck: id=EveryPort rule=CHAIN range=1..k from=Link end=End -->
$$
E_i+d_i J=Y
$$

<!-- fcheck: id=EveryHole rule=ADD range=1..k from=Lower,EveryPort -->
$$
X_i+(b_i+d_i)*J=Y
$$

<!-- fcheck: id=ReplaceFlag rule=SUBST range=1..k from=EveryHole using=DownFlag -->
$$
X_i+(m_i-d_i+d_i)*J=Y
$$

<!-- fcheck: id=DirectHole rule=ALGEBRA range=1..k from=ReplaceFlag -->
$$
X_i+m_i J=Y
$$

## 另一条代入路径

直接对原始连续方程求和，在求和体中一次替换全部同类结构，结果与先逐段代入再求和的路径一致。

<!-- fcheck: id=Before rule=SUM from=Local -->
$$
\sum_{i=1}^{k}(-F_{i-1}+F_i+q_i)=Q*\sum_{i=1}^{k}(d_{i-1}*(1-d_i))
$$
<!-- fcheck: id=After rule=SUBST from=Before using=Binary -->
$$
\sum_{i=1}^{k}(-F_{i-1}+F_i+q_i)=Q*\sum_{i=1}^{k}(d_{i-1}-d_i)
$$
