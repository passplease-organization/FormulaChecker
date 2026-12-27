# 由局部接口推出整体方程并反向检查

## 流量与能量修正项

<!-- fcheck: id=Difference rule=SUBST from=Jump using=Down,Up -->
$$
J=\frac{R^2}{2S^2}-\frac{(Q-R)^2}{2S^2}+h
$$

<!-- fcheck: id=Compact rule=ALGEBRA from=Difference -->
$$
J=\frac{Q*(2R-Q)}{2S^2}+h
$$

从原式两个相反的速度修正项分别核对上下支路符号。

<!-- fcheck: id=LowerSign rule=ALGEBRA -->
$$
h-\frac{Q*(Q-2R)}{2S^2}=h+\frac{R^2-(Q-R)^2}{2S^2}
$$

<!-- fcheck: id=UpperSign rule=ALGEBRA -->
$$
h+\frac{Q*(2R-Q)}{2S^2}=h+\frac{R^2-(Q-R)^2}{2S^2}
$$

<!-- fcheck: id=BottomSign rule=ALGEBRA -->
$$
h+\frac{B^2-(B-Q)^2}{2S^2}=h+\frac{Q*(2B-Q)}{2S^2}
$$

<!-- fcheck: id=Total rule=ADD from=C1,Tail -->
$$
-F_{0}+B+q_{1}=Q
$$

下行流量由棒端以下所有出口相加。逐段验证下游累计式，并在棒端所在段检查局部下行流量。

<!-- fcheck: id=UpperFlow rule=ADD from=Total,FlowName -->
$$
R=Q+F_{0}-d_{1}*q_{1}
$$

<!-- fcheck: id=Flow1 rule=ALGEBRA from=Tail -->
$$
-F_{1}+B=d_{2}*Q
$$

## 接口逐段相消

<!-- fcheck: id=Link1 rule=SUB from=L1,T1 -->
$$
E_{0}-E_{1}+(1-d_{2})*J=0
$$

<!-- fcheck: id=Side1 rule=ADD from=L1,End -->
$$
X_{1}+d_{1}*J=Y
$$

<!-- fcheck: id=Port0 rule=ADD from=Link1,End -->
$$
E_{0}+1*J=Y
$$

## 每个棒端位置分别推导底孔方程，随后合并

<!-- fcheck: id=Position rule=SPLIT -->
$$
d_{1},d_{2}
$$

<!-- fcheck: id=At1 rule=CASE when=d_{2}:0 via=ADD from=Rod,End -->
$$
P=Y
$$

<!-- fcheck: id=Local1 rule=CASE when=d_{2}:0 via=ADD from=FlowName,Flow1 -->
$$
R=F_{1}+(1-d_{1})*q_{1}
$$

<!-- fcheck: id=AtEnd rule=CASE when=d_{2}:1 from=Rod -->
$$
P=Y
$$

<!-- fcheck: id=LocalEnd rule=CASE when=d_{2}:1 from=FlowName -->
$$
R=B
$$

<!-- fcheck: id=Bottom rule=MERGE over=all from=At1,AtEnd -->
$$
P=Y
$$

## 直接写出的顶部及第 i 孔式

<!-- fcheck: id=Top rule=SUB from=Port0,Bottom -->
$$
P-J=E_{0}
$$

<!-- fcheck: id=TopExpanded rule=SUBST from=Top using=Jump -->
$$
P-(U-V+h)=E_{0}
$$

<!-- fcheck: id=TopCompare rule=ALGEBRA from=TopExpanded -->
$$
P-U+V=E_{0}+h
$$

<!-- fcheck: id=Direct1 rule=SUB from=Side1,Bottom -->
$$
P-d_{1}*J=X_{1}
$$

<!-- fcheck: id=Expanded1 rule=SUBST from=Direct1 using=Jump -->
$$
P-d_{1}*(U-V+h)=X_{1}
$$

<!-- fcheck: id=Compare1 rule=ALGEBRA from=Expanded1 -->
$$
P-U+(1-d_{1})*U+d_{1}*V=X_{1}+d_{1}*h
$$

## 反向检查

将直接解与接口恢复表达式代回局部残差。以下各式不引用任何已知等式。

<!-- fcheck: id=RecoverL1 rule=ALGEBRA -->
$$
(P-d_{1}*J)+d_{1}*(1-d_{2})*J=(P-d_{2}*J)
$$

<!-- fcheck: id=RecoverT1 rule=ALGEBRA -->
$$
(P-d_{1}*J)=(P-1*J)+1*(1-d_{1})*J
$$

<!-- fcheck: id=RecoverC1 rule=ALGEBRA -->
$$
-(B+q_{1}-1*Q)+(B-d_{2}*Q)+q_{1}=1*(1-d_{2})*Q
$$

<!-- fcheck: id=RecoverEnd rule=ALGEBRA -->
$$
(P-d_{2}*J)+d_{2}*J=P
$$

<!-- fcheck: id=RecoverTail rule=ALGEBRA -->
$$
-(B-d_{2}*Q)+B=d_{2}*Q
$$

<!-- fcheck: id=RecoverRod rule=ALGEBRA -->
$$
P=\begin{cases}
(P-d_{2}*J) & d_{2}=0\\
P & d_{2}=1
\end{cases}
$$
