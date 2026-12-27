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

<!-- fcheck: id=Total rule=ADD from=C1,C2,C3,C4,C5,C6,Tail -->
$$
-F_{0}+B+q_{1}+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}=Q
$$

下行流量由棒端以下所有出口相加。逐段验证下游累计式，并在棒端所在段检查局部下行流量。

<!-- fcheck: id=UpperFlow rule=ADD from=Total,FlowName -->
$$
R=Q+F_{0}-d_{1}*q_{1}-d_{3}*q_{2}-d_{5}*q_{3}-d_{7}*q_{4}-d_{9}*q_{5}-d_{11}*q_{6}
$$

<!-- fcheck: id=Flow6 rule=ALGEBRA from=Tail -->
$$
-F_{6}+B=d_{12}*Q
$$

<!-- fcheck: id=Flow5 rule=ADD from=C6,Tail -->
$$
-F_{5}+B+q_{6}=d_{10}*Q
$$

<!-- fcheck: id=Flow4 rule=ADD from=C5,C6,Tail -->
$$
-F_{4}+B+q_{5}+q_{6}=d_{8}*Q
$$

<!-- fcheck: id=Flow3 rule=ADD from=C4,C5,C6,Tail -->
$$
-F_{3}+B+q_{4}+q_{5}+q_{6}=d_{6}*Q
$$

<!-- fcheck: id=Flow2 rule=ADD from=C3,C4,C5,C6,Tail -->
$$
-F_{2}+B+q_{3}+q_{4}+q_{5}+q_{6}=d_{4}*Q
$$

<!-- fcheck: id=Flow1 rule=ADD from=C2,C3,C4,C5,C6,Tail -->
$$
-F_{1}+B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}=d_{2}*Q
$$

## 接口逐段相消

<!-- fcheck: id=Link6 rule=SUB from=L6,T6 -->
$$
E_{5}-E_{6}+(d_{10}-d_{12})*J=0
$$

<!-- fcheck: id=Side6 rule=ADD from=L6,End -->
$$
X_{6}+d_{11}*J=Y
$$

<!-- fcheck: id=Port5 rule=ADD from=Link6,End -->
$$
E_{5}+d_{10}*J=Y
$$

<!-- fcheck: id=Link5 rule=SUB from=L5,T5 -->
$$
E_{4}-E_{5}+(d_{8}-d_{10})*J=0
$$

<!-- fcheck: id=Side5 rule=ADD from=L5,Port5 -->
$$
X_{5}+d_{9}*J=Y
$$

<!-- fcheck: id=Port4 rule=ADD from=Link5,Port5 -->
$$
E_{4}+d_{8}*J=Y
$$

<!-- fcheck: id=Link4 rule=SUB from=L4,T4 -->
$$
E_{3}-E_{4}+(d_{6}-d_{8})*J=0
$$

<!-- fcheck: id=Side4 rule=ADD from=L4,Port4 -->
$$
X_{4}+d_{7}*J=Y
$$

<!-- fcheck: id=Port3 rule=ADD from=Link4,Port4 -->
$$
E_{3}+d_{6}*J=Y
$$

<!-- fcheck: id=Link3 rule=SUB from=L3,T3 -->
$$
E_{2}-E_{3}+(d_{4}-d_{6})*J=0
$$

<!-- fcheck: id=Side3 rule=ADD from=L3,Port3 -->
$$
X_{3}+d_{5}*J=Y
$$

<!-- fcheck: id=Port2 rule=ADD from=Link3,Port3 -->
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
d_{1},d_{2},d_{3},d_{4},d_{5},d_{6},d_{7},d_{8},d_{9},d_{10},d_{11},d_{12}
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

<!-- fcheck: id=At3 rule=CASE when=d_{6}:0,d_{4}:1 via=ADD from=Rod,Port3 -->
$$
P=Y
$$

<!-- fcheck: id=Local3 rule=CASE when=d_{6}:0,d_{4}:1 via=ADD from=FlowName,Flow3 -->
$$
R=F_{3}+(1-d_{5})*q_{3}
$$

<!-- fcheck: id=At4 rule=CASE when=d_{8}:0,d_{6}:1 via=ADD from=Rod,Port4 -->
$$
P=Y
$$

<!-- fcheck: id=Local4 rule=CASE when=d_{8}:0,d_{6}:1 via=ADD from=FlowName,Flow4 -->
$$
R=F_{4}+(1-d_{7})*q_{4}
$$

<!-- fcheck: id=At5 rule=CASE when=d_{10}:0,d_{8}:1 via=ADD from=Rod,Port5 -->
$$
P=Y
$$

<!-- fcheck: id=Local5 rule=CASE when=d_{10}:0,d_{8}:1 via=ADD from=FlowName,Flow5 -->
$$
R=F_{5}+(1-d_{9})*q_{5}
$$

<!-- fcheck: id=At6 rule=CASE when=d_{12}:0,d_{10}:1 via=ADD from=Rod,End -->
$$
P=Y
$$

<!-- fcheck: id=Local6 rule=CASE when=d_{12}:0,d_{10}:1 via=ADD from=FlowName,Flow6 -->
$$
R=F_{6}+(1-d_{11})*q_{6}
$$

<!-- fcheck: id=AtEnd rule=CASE when=d_{12}:1 from=Rod -->
$$
P=Y
$$

<!-- fcheck: id=LocalEnd rule=CASE when=d_{12}:1 from=FlowName -->
$$
R=B
$$

<!-- fcheck: id=Bottom rule=MERGE over=all from=At1,At2,At3,At4,At5,At6,AtEnd -->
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

<!-- fcheck: id=Direct4 rule=SUB from=Side4,Bottom -->
$$
P-d_{7}*J=X_{4}
$$

<!-- fcheck: id=Expanded4 rule=SUBST from=Direct4 using=Jump -->
$$
P-d_{7}*(U-V+h)=X_{4}
$$

<!-- fcheck: id=Compare4 rule=ALGEBRA from=Expanded4 -->
$$
P-U+(1-d_{7})*U+d_{7}*V=X_{4}+d_{7}*h
$$

<!-- fcheck: id=Direct5 rule=SUB from=Side5,Bottom -->
$$
P-d_{9}*J=X_{5}
$$

<!-- fcheck: id=Expanded5 rule=SUBST from=Direct5 using=Jump -->
$$
P-d_{9}*(U-V+h)=X_{5}
$$

<!-- fcheck: id=Compare5 rule=ALGEBRA from=Expanded5 -->
$$
P-U+(1-d_{9})*U+d_{9}*V=X_{5}+d_{9}*h
$$

<!-- fcheck: id=Direct6 rule=SUB from=Side6,Bottom -->
$$
P-d_{11}*J=X_{6}
$$

<!-- fcheck: id=Expanded6 rule=SUBST from=Direct6 using=Jump -->
$$
P-d_{11}*(U-V+h)=X_{6}
$$

<!-- fcheck: id=Compare6 rule=ALGEBRA from=Expanded6 -->
$$
P-U+(1-d_{11})*U+d_{11}*V=X_{6}+d_{11}*h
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
-(B+q_{1}+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}-1*Q)+(B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}-d_{2}*Q)+q_{1}=1*(1-d_{2})*Q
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
-(B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}-d_{2}*Q)+(B+q_{3}+q_{4}+q_{5}+q_{6}-d_{4}*Q)+q_{2}=d_{2}*(1-d_{4})*Q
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
-(B+q_{3}+q_{4}+q_{5}+q_{6}-d_{4}*Q)+(B+q_{4}+q_{5}+q_{6}-d_{6}*Q)+q_{3}=d_{4}*(1-d_{6})*Q
$$

<!-- fcheck: id=RecoverL4 rule=ALGEBRA -->
$$
(P-d_{7}*J)+d_{7}*(1-d_{8})*J=(P-d_{8}*J)
$$

<!-- fcheck: id=RecoverT4 rule=ALGEBRA -->
$$
(P-d_{7}*J)=(P-d_{6}*J)+d_{6}*(1-d_{7})*J
$$

<!-- fcheck: id=RecoverC4 rule=ALGEBRA -->
$$
-(B+q_{4}+q_{5}+q_{6}-d_{6}*Q)+(B+q_{5}+q_{6}-d_{8}*Q)+q_{4}=d_{6}*(1-d_{8})*Q
$$

<!-- fcheck: id=RecoverL5 rule=ALGEBRA -->
$$
(P-d_{9}*J)+d_{9}*(1-d_{10})*J=(P-d_{10}*J)
$$

<!-- fcheck: id=RecoverT5 rule=ALGEBRA -->
$$
(P-d_{9}*J)=(P-d_{8}*J)+d_{8}*(1-d_{9})*J
$$

<!-- fcheck: id=RecoverC5 rule=ALGEBRA -->
$$
-(B+q_{5}+q_{6}-d_{8}*Q)+(B+q_{6}-d_{10}*Q)+q_{5}=d_{8}*(1-d_{10})*Q
$$

<!-- fcheck: id=RecoverL6 rule=ALGEBRA -->
$$
(P-d_{11}*J)+d_{11}*(1-d_{12})*J=(P-d_{12}*J)
$$

<!-- fcheck: id=RecoverT6 rule=ALGEBRA -->
$$
(P-d_{11}*J)=(P-d_{10}*J)+d_{10}*(1-d_{11})*J
$$

<!-- fcheck: id=RecoverC6 rule=ALGEBRA -->
$$
-(B+q_{6}-d_{10}*Q)+(B-d_{12}*Q)+q_{6}=d_{10}*(1-d_{12})*Q
$$

<!-- fcheck: id=RecoverEnd rule=ALGEBRA -->
$$
(P-d_{12}*J)+d_{12}*J=P
$$

<!-- fcheck: id=RecoverTail rule=ALGEBRA -->
$$
-(B-d_{12}*Q)+B=d_{12}*Q
$$

<!-- fcheck: id=RecoverRod rule=ALGEBRA -->
$$
P=\begin{cases}
(P-d_{2}*J) & d_{2}=0\\
(P-d_{4}*J) & d_{4}=0,d_{2}=1\\
(P-d_{6}*J) & d_{6}=0,d_{4}=1\\
(P-d_{8}*J) & d_{8}=0,d_{6}=1\\
(P-d_{10}*J) & d_{10}=0,d_{8}=1\\
(P-d_{12}*J) & d_{12}=0,d_{10}=1\\
P & d_{12}=1
\end{cases}
$$
