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

<!-- fcheck: id=Total rule=ADD from=C1,C2,C3,Tail -->
$$
-F_{0}+B+q_{1}+q_{2}+q_{3}=Q
$$

下行流量由棒端以下所有出口相加。逐段验证下游累计式，并在棒端所在段检查局部下行流量。

<!-- fcheck: id=UpperFlow rule=ADD from=Total,FlowName -->
$$
R=Q+F_{0}-d_{1}*q_{1}-d_{3}*q_{2}-d_{5}*q_{3}
$$

<!-- fcheck: id=Flow3 rule=ALGEBRA from=Tail -->
$$
-F_{3}+B=d_{6}*Q
$$

<!-- fcheck: id=Flow2 rule=ADD from=C3,Tail -->
$$
-F_{2}+B+q_{3}=d_{4}*Q
$$

<!-- fcheck: id=Flow1 rule=ADD from=C2,C3,Tail -->
$$
-F_{1}+B+q_{2}+q_{3}=d_{2}*Q
$$

## 接口逐段相消

<!-- fcheck: id=Link3 rule=SUB from=L3,T3 -->
$$
E_{2}-E_{3}+(d_{4}-d_{6})*J=0
$$

<!-- fcheck: id=Side3 rule=ADD from=L3,End -->
$$
X_{3}+d_{5}*J=Y
$$

<!-- fcheck: id=Port2 rule=ADD from=Link3,End -->
$$
E_{2}+d_{4}*J=Y
$$

<!-- fcheck: id=Link2 rule=SUB from=L2,T2 -->
$$
E_{1}-E_{2}+(d_{2}-d_{4})*J=0
$$

<!-- fcheck: id=Side2 rule=ADD from=L2,Port2 -->
$$
X_{2}+d_{3}*J=Y
$$

<!-- fcheck: id=Port1 rule=ADD from=Link2,Port2 -->
$$
E_{1}+d_{2}*J=Y
$$

<!-- fcheck: id=Link1 rule=SUB from=L1,T1 -->
$$
E_{0}-E_{1}+(1-d_{2})*J=0
$$

<!-- fcheck: id=Side1 rule=ADD from=L1,Port1 -->
$$
X_{1}+d_{1}*J=Y
$$

<!-- fcheck: id=Port0 rule=ADD from=Link1,Port1 -->
$$
E_{0}+1*J=Y
$$

## 每个棒端位置分别推导底孔方程，随后合并

<!-- fcheck: id=Position rule=SPLIT -->
$$
d_{1},d_{2},d_{3},d_{4},d_{5},d_{6}
$$

<!-- fcheck: id=At1 rule=CASE when=d_{2}:0 via=ADD from=Rod,Port1 -->
$$
P=Y
$$

<!-- fcheck: id=Local1 rule=CASE when=d_{2}:0 via=ADD from=FlowName,Flow1 -->
$$
R=F_{1}+(1-d_{1})*q_{1}
$$

<!-- fcheck: id=At2 rule=CASE when=d_{4}:0,d_{2}:1 via=ADD from=Rod,Port2 -->
$$
P=Y
$$

<!-- fcheck: id=Local2 rule=CASE when=d_{4}:0,d_{2}:1 via=ADD from=FlowName,Flow2 -->
$$
R=F_{2}+(1-d_{3})*q_{2}
$$

<!-- fcheck: id=At3 rule=CASE when=d_{6}:0,d_{4}:1 via=ADD from=Rod,End -->
$$
P=Y
$$

<!-- fcheck: id=Local3 rule=CASE when=d_{6}:0,d_{4}:1 via=ADD from=FlowName,Flow3 -->
$$
R=F_{3}+(1-d_{5})*q_{3}
$$

<!-- fcheck: id=AtEnd rule=CASE when=d_{6}:1 from=Rod -->
$$
P=Y
$$

<!-- fcheck: id=LocalEnd rule=CASE when=d_{6}:1 from=FlowName -->
$$
R=B
$$

<!-- fcheck: id=Bottom rule=MERGE over=all from=At1,At2,At3,AtEnd -->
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

<!-- fcheck: id=Direct2 rule=SUB from=Side2,Bottom -->
$$
P-d_{3}*J=X_{2}
$$

<!-- fcheck: id=Expanded2 rule=SUBST from=Direct2 using=Jump -->
$$
P-d_{3}*(U-V+h)=X_{2}
$$

<!-- fcheck: id=Compare2 rule=ALGEBRA from=Expanded2 -->
$$
P-U+(1-d_{3})*U+d_{3}*V=X_{2}+d_{3}*h
$$

<!-- fcheck: id=Direct3 rule=SUB from=Side3,Bottom -->
$$
P-d_{5}*J=X_{3}
$$

<!-- fcheck: id=Expanded3 rule=SUBST from=Direct3 using=Jump -->
$$
P-d_{5}*(U-V+h)=X_{3}
$$

<!-- fcheck: id=Compare3 rule=ALGEBRA from=Expanded3 -->
$$
P-U+(1-d_{5})*U+d_{5}*V=X_{3}+d_{5}*h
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
-(B+q_{1}+q_{2}+q_{3}-1*Q)+(B+q_{2}+q_{3}-d_{2}*Q)+q_{1}=1*(1-d_{2})*Q
$$

<!-- fcheck: id=RecoverL2 rule=ALGEBRA -->
$$
(P-d_{3}*J)+d_{3}*(1-d_{4})*J=(P-d_{4}*J)
$$

<!-- fcheck: id=RecoverT2 rule=ALGEBRA -->
$$
(P-d_{3}*J)=(P-d_{2}*J)+d_{2}*(1-d_{3})*J
$$

<!-- fcheck: id=RecoverC2 rule=ALGEBRA -->
$$
-(B+q_{2}+q_{3}-d_{2}*Q)+(B+q_{3}-d_{4}*Q)+q_{2}=d_{2}*(1-d_{4})*Q
$$

<!-- fcheck: id=RecoverL3 rule=ALGEBRA -->
$$
(P-d_{5}*J)+d_{5}*(1-d_{6})*J=(P-d_{6}*J)
$$

<!-- fcheck: id=RecoverT3 rule=ALGEBRA -->
$$
(P-d_{5}*J)=(P-d_{4}*J)+d_{4}*(1-d_{5})*J
$$

<!-- fcheck: id=RecoverC3 rule=ALGEBRA -->
$$
-(B+q_{3}-d_{4}*Q)+(B-d_{6}*Q)+q_{3}=d_{4}*(1-d_{6})*Q
$$

<!-- fcheck: id=RecoverEnd rule=ALGEBRA -->
$$
(P-d_{6}*J)+d_{6}*J=P
$$

<!-- fcheck: id=RecoverTail rule=ALGEBRA -->
$$
-(B-d_{6}*Q)+B=d_{6}*Q
$$

<!-- fcheck: id=RecoverRod rule=ALGEBRA -->
$$
P=\begin{cases}
(P-d_{2}*J) & d_{2}=0\\
(P-d_{4}*J) & d_{4}=0,d_{2}=1\\
(P-d_{6}*J) & d_{6}=0,d_{4}=1\\
P & d_{6}=1
\end{cases}
$$
