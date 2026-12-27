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

<!-- fcheck: id=Total rule=ADD from=C1,C2,C3,C4,C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{0}+B+q_{1}+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=Q
$$

下行流量由棒端以下所有出口相加。逐段验证下游累计式，并在棒端所在段检查局部下行流量。

<!-- fcheck: id=UpperFlow rule=ADD from=Total,FlowName -->
$$
R=Q+F_{0}-d_{1}*q_{1}-d_{3}*q_{2}-d_{5}*q_{3}-d_{7}*q_{4}-d_{9}*q_{5}-d_{11}*q_{6}-d_{13}*q_{7}-d_{15}*q_{8}-d_{17}*q_{9}-d_{19}*q_{10}-d_{21}*q_{11}-d_{23}*q_{12}-d_{25}*q_{13}-d_{27}*q_{14}-d_{29}*q_{15}-d_{31}*q_{16}-d_{33}*q_{17}-d_{35}*q_{18}-d_{37}*q_{19}-d_{39}*q_{20}-d_{41}*q_{21}-d_{43}*q_{22}-d_{45}*q_{23}-d_{47}*q_{24}
$$

<!-- fcheck: id=Flow24 rule=ALGEBRA from=Tail -->
$$
-F_{24}+B=d_{48}*Q
$$

<!-- fcheck: id=Flow23 rule=ADD from=C24,Tail -->
$$
-F_{23}+B+q_{24}=d_{46}*Q
$$

<!-- fcheck: id=Flow22 rule=ADD from=C23,C24,Tail -->
$$
-F_{22}+B+q_{23}+q_{24}=d_{44}*Q
$$

<!-- fcheck: id=Flow21 rule=ADD from=C22,C23,C24,Tail -->
$$
-F_{21}+B+q_{22}+q_{23}+q_{24}=d_{42}*Q
$$

<!-- fcheck: id=Flow20 rule=ADD from=C21,C22,C23,C24,Tail -->
$$
-F_{20}+B+q_{21}+q_{22}+q_{23}+q_{24}=d_{40}*Q
$$

<!-- fcheck: id=Flow19 rule=ADD from=C20,C21,C22,C23,C24,Tail -->
$$
-F_{19}+B+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{38}*Q
$$

<!-- fcheck: id=Flow18 rule=ADD from=C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{18}+B+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{36}*Q
$$

<!-- fcheck: id=Flow17 rule=ADD from=C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{17}+B+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{34}*Q
$$

<!-- fcheck: id=Flow16 rule=ADD from=C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{16}+B+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{32}*Q
$$

<!-- fcheck: id=Flow15 rule=ADD from=C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{15}+B+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{30}*Q
$$

<!-- fcheck: id=Flow14 rule=ADD from=C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{14}+B+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{28}*Q
$$

<!-- fcheck: id=Flow13 rule=ADD from=C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{13}+B+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{26}*Q
$$

<!-- fcheck: id=Flow12 rule=ADD from=C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{12}+B+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{24}*Q
$$

<!-- fcheck: id=Flow11 rule=ADD from=C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{11}+B+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{22}*Q
$$

<!-- fcheck: id=Flow10 rule=ADD from=C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{10}+B+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{20}*Q
$$

<!-- fcheck: id=Flow9 rule=ADD from=C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{9}+B+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{18}*Q
$$

<!-- fcheck: id=Flow8 rule=ADD from=C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{8}+B+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{16}*Q
$$

<!-- fcheck: id=Flow7 rule=ADD from=C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{7}+B+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{14}*Q
$$

<!-- fcheck: id=Flow6 rule=ADD from=C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{6}+B+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{12}*Q
$$

<!-- fcheck: id=Flow5 rule=ADD from=C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{5}+B+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{10}*Q
$$

<!-- fcheck: id=Flow4 rule=ADD from=C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{4}+B+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{8}*Q
$$

<!-- fcheck: id=Flow3 rule=ADD from=C4,C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{3}+B+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{6}*Q
$$

<!-- fcheck: id=Flow2 rule=ADD from=C3,C4,C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{2}+B+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{4}*Q
$$

<!-- fcheck: id=Flow1 rule=ADD from=C2,C3,C4,C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,Tail -->
$$
-F_{1}+B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}=d_{2}*Q
$$

## 接口逐段相消

<!-- fcheck: id=Link24 rule=SUB from=L24,T24 -->
$$
E_{23}-E_{24}+(d_{46}-d_{48})*J=0
$$

<!-- fcheck: id=Side24 rule=ADD from=L24,End -->
$$
X_{24}+d_{47}*J=Y
$$

<!-- fcheck: id=Port23 rule=ADD from=Link24,End -->
$$
E_{23}+d_{46}*J=Y
$$

<!-- fcheck: id=Link23 rule=SUB from=L23,T23 -->
$$
E_{22}-E_{23}+(d_{44}-d_{46})*J=0
$$

<!-- fcheck: id=Side23 rule=ADD from=L23,Port23 -->
$$
X_{23}+d_{45}*J=Y
$$

<!-- fcheck: id=Port22 rule=ADD from=Link23,Port23 -->
$$
E_{22}+d_{44}*J=Y
$$

<!-- fcheck: id=Link22 rule=SUB from=L22,T22 -->
$$
E_{21}-E_{22}+(d_{42}-d_{44})*J=0
$$

<!-- fcheck: id=Side22 rule=ADD from=L22,Port22 -->
$$
X_{22}+d_{43}*J=Y
$$

<!-- fcheck: id=Port21 rule=ADD from=Link22,Port22 -->
$$
E_{21}+d_{42}*J=Y
$$

<!-- fcheck: id=Link21 rule=SUB from=L21,T21 -->
$$
E_{20}-E_{21}+(d_{40}-d_{42})*J=0
$$

<!-- fcheck: id=Side21 rule=ADD from=L21,Port21 -->
$$
X_{21}+d_{41}*J=Y
$$

<!-- fcheck: id=Port20 rule=ADD from=Link21,Port21 -->
$$
E_{20}+d_{40}*J=Y
$$

<!-- fcheck: id=Link20 rule=SUB from=L20,T20 -->
$$
E_{19}-E_{20}+(d_{38}-d_{40})*J=0
$$

<!-- fcheck: id=Side20 rule=ADD from=L20,Port20 -->
$$
X_{20}+d_{39}*J=Y
$$

<!-- fcheck: id=Port19 rule=ADD from=Link20,Port20 -->
$$
E_{19}+d_{38}*J=Y
$$

<!-- fcheck: id=Link19 rule=SUB from=L19,T19 -->
$$
E_{18}-E_{19}+(d_{36}-d_{38})*J=0
$$

<!-- fcheck: id=Side19 rule=ADD from=L19,Port19 -->
$$
X_{19}+d_{37}*J=Y
$$

<!-- fcheck: id=Port18 rule=ADD from=Link19,Port19 -->
$$
E_{18}+d_{36}*J=Y
$$

<!-- fcheck: id=Link18 rule=SUB from=L18,T18 -->
$$
E_{17}-E_{18}+(d_{34}-d_{36})*J=0
$$

<!-- fcheck: id=Side18 rule=ADD from=L18,Port18 -->
$$
X_{18}+d_{35}*J=Y
$$

<!-- fcheck: id=Port17 rule=ADD from=Link18,Port18 -->
$$
E_{17}+d_{34}*J=Y
$$

<!-- fcheck: id=Link17 rule=SUB from=L17,T17 -->
$$
E_{16}-E_{17}+(d_{32}-d_{34})*J=0
$$

<!-- fcheck: id=Side17 rule=ADD from=L17,Port17 -->
$$
X_{17}+d_{33}*J=Y
$$

<!-- fcheck: id=Port16 rule=ADD from=Link17,Port17 -->
$$
E_{16}+d_{32}*J=Y
$$

<!-- fcheck: id=Link16 rule=SUB from=L16,T16 -->
$$
E_{15}-E_{16}+(d_{30}-d_{32})*J=0
$$

<!-- fcheck: id=Side16 rule=ADD from=L16,Port16 -->
$$
X_{16}+d_{31}*J=Y
$$

<!-- fcheck: id=Port15 rule=ADD from=Link16,Port16 -->
$$
E_{15}+d_{30}*J=Y
$$

<!-- fcheck: id=Link15 rule=SUB from=L15,T15 -->
$$
E_{14}-E_{15}+(d_{28}-d_{30})*J=0
$$

<!-- fcheck: id=Side15 rule=ADD from=L15,Port15 -->
$$
X_{15}+d_{29}*J=Y
$$

<!-- fcheck: id=Port14 rule=ADD from=Link15,Port15 -->
$$
E_{14}+d_{28}*J=Y
$$

<!-- fcheck: id=Link14 rule=SUB from=L14,T14 -->
$$
E_{13}-E_{14}+(d_{26}-d_{28})*J=0
$$

<!-- fcheck: id=Side14 rule=ADD from=L14,Port14 -->
$$
X_{14}+d_{27}*J=Y
$$

<!-- fcheck: id=Port13 rule=ADD from=Link14,Port14 -->
$$
E_{13}+d_{26}*J=Y
$$

<!-- fcheck: id=Link13 rule=SUB from=L13,T13 -->
$$
E_{12}-E_{13}+(d_{24}-d_{26})*J=0
$$

<!-- fcheck: id=Side13 rule=ADD from=L13,Port13 -->
$$
X_{13}+d_{25}*J=Y
$$

<!-- fcheck: id=Port12 rule=ADD from=Link13,Port13 -->
$$
E_{12}+d_{24}*J=Y
$$

<!-- fcheck: id=Link12 rule=SUB from=L12,T12 -->
$$
E_{11}-E_{12}+(d_{22}-d_{24})*J=0
$$

<!-- fcheck: id=Side12 rule=ADD from=L12,Port12 -->
$$
X_{12}+d_{23}*J=Y
$$

<!-- fcheck: id=Port11 rule=ADD from=Link12,Port12 -->
$$
E_{11}+d_{22}*J=Y
$$

<!-- fcheck: id=Link11 rule=SUB from=L11,T11 -->
$$
E_{10}-E_{11}+(d_{20}-d_{22})*J=0
$$

<!-- fcheck: id=Side11 rule=ADD from=L11,Port11 -->
$$
X_{11}+d_{21}*J=Y
$$

<!-- fcheck: id=Port10 rule=ADD from=Link11,Port11 -->
$$
E_{10}+d_{20}*J=Y
$$

<!-- fcheck: id=Link10 rule=SUB from=L10,T10 -->
$$
E_{9}-E_{10}+(d_{18}-d_{20})*J=0
$$

<!-- fcheck: id=Side10 rule=ADD from=L10,Port10 -->
$$
X_{10}+d_{19}*J=Y
$$

<!-- fcheck: id=Port9 rule=ADD from=Link10,Port10 -->
$$
E_{9}+d_{18}*J=Y
$$

<!-- fcheck: id=Link9 rule=SUB from=L9,T9 -->
$$
E_{8}-E_{9}+(d_{16}-d_{18})*J=0
$$

<!-- fcheck: id=Side9 rule=ADD from=L9,Port9 -->
$$
X_{9}+d_{17}*J=Y
$$

<!-- fcheck: id=Port8 rule=ADD from=Link9,Port9 -->
$$
E_{8}+d_{16}*J=Y
$$

<!-- fcheck: id=Link8 rule=SUB from=L8,T8 -->
$$
E_{7}-E_{8}+(d_{14}-d_{16})*J=0
$$

<!-- fcheck: id=Side8 rule=ADD from=L8,Port8 -->
$$
X_{8}+d_{15}*J=Y
$$

<!-- fcheck: id=Port7 rule=ADD from=Link8,Port8 -->
$$
E_{7}+d_{14}*J=Y
$$

<!-- fcheck: id=Link7 rule=SUB from=L7,T7 -->
$$
E_{6}-E_{7}+(d_{12}-d_{14})*J=0
$$

<!-- fcheck: id=Side7 rule=ADD from=L7,Port7 -->
$$
X_{7}+d_{13}*J=Y
$$

<!-- fcheck: id=Port6 rule=ADD from=Link7,Port7 -->
$$
E_{6}+d_{12}*J=Y
$$

<!-- fcheck: id=Link6 rule=SUB from=L6,T6 -->
$$
E_{5}-E_{6}+(d_{10}-d_{12})*J=0
$$

<!-- fcheck: id=Side6 rule=ADD from=L6,Port6 -->
$$
X_{6}+d_{11}*J=Y
$$

<!-- fcheck: id=Port5 rule=ADD from=Link6,Port6 -->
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
d_{1},d_{2},d_{3},d_{4},d_{5},d_{6},d_{7},d_{8},d_{9},d_{10},d_{11},d_{12},d_{13},d_{14},d_{15},d_{16},d_{17},d_{18},d_{19},d_{20},d_{21},d_{22},d_{23},d_{24},d_{25},d_{26},d_{27},d_{28},d_{29},d_{30},d_{31},d_{32},d_{33},d_{34},d_{35},d_{36},d_{37},d_{38},d_{39},d_{40},d_{41},d_{42},d_{43},d_{44},d_{45},d_{46},d_{47},d_{48}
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

<!-- fcheck: id=At6 rule=CASE when=d_{12}:0,d_{10}:1 via=ADD from=Rod,Port6 -->
$$
P=Y
$$

<!-- fcheck: id=Local6 rule=CASE when=d_{12}:0,d_{10}:1 via=ADD from=FlowName,Flow6 -->
$$
R=F_{6}+(1-d_{11})*q_{6}
$$

<!-- fcheck: id=At7 rule=CASE when=d_{14}:0,d_{12}:1 via=ADD from=Rod,Port7 -->
$$
P=Y
$$

<!-- fcheck: id=Local7 rule=CASE when=d_{14}:0,d_{12}:1 via=ADD from=FlowName,Flow7 -->
$$
R=F_{7}+(1-d_{13})*q_{7}
$$

<!-- fcheck: id=At8 rule=CASE when=d_{16}:0,d_{14}:1 via=ADD from=Rod,Port8 -->
$$
P=Y
$$

<!-- fcheck: id=Local8 rule=CASE when=d_{16}:0,d_{14}:1 via=ADD from=FlowName,Flow8 -->
$$
R=F_{8}+(1-d_{15})*q_{8}
$$

<!-- fcheck: id=At9 rule=CASE when=d_{18}:0,d_{16}:1 via=ADD from=Rod,Port9 -->
$$
P=Y
$$

<!-- fcheck: id=Local9 rule=CASE when=d_{18}:0,d_{16}:1 via=ADD from=FlowName,Flow9 -->
$$
R=F_{9}+(1-d_{17})*q_{9}
$$

<!-- fcheck: id=At10 rule=CASE when=d_{20}:0,d_{18}:1 via=ADD from=Rod,Port10 -->
$$
P=Y
$$

<!-- fcheck: id=Local10 rule=CASE when=d_{20}:0,d_{18}:1 via=ADD from=FlowName,Flow10 -->
$$
R=F_{10}+(1-d_{19})*q_{10}
$$

<!-- fcheck: id=At11 rule=CASE when=d_{22}:0,d_{20}:1 via=ADD from=Rod,Port11 -->
$$
P=Y
$$

<!-- fcheck: id=Local11 rule=CASE when=d_{22}:0,d_{20}:1 via=ADD from=FlowName,Flow11 -->
$$
R=F_{11}+(1-d_{21})*q_{11}
$$

<!-- fcheck: id=At12 rule=CASE when=d_{24}:0,d_{22}:1 via=ADD from=Rod,Port12 -->
$$
P=Y
$$

<!-- fcheck: id=Local12 rule=CASE when=d_{24}:0,d_{22}:1 via=ADD from=FlowName,Flow12 -->
$$
R=F_{12}+(1-d_{23})*q_{12}
$$

<!-- fcheck: id=At13 rule=CASE when=d_{26}:0,d_{24}:1 via=ADD from=Rod,Port13 -->
$$
P=Y
$$

<!-- fcheck: id=Local13 rule=CASE when=d_{26}:0,d_{24}:1 via=ADD from=FlowName,Flow13 -->
$$
R=F_{13}+(1-d_{25})*q_{13}
$$

<!-- fcheck: id=At14 rule=CASE when=d_{28}:0,d_{26}:1 via=ADD from=Rod,Port14 -->
$$
P=Y
$$

<!-- fcheck: id=Local14 rule=CASE when=d_{28}:0,d_{26}:1 via=ADD from=FlowName,Flow14 -->
$$
R=F_{14}+(1-d_{27})*q_{14}
$$

<!-- fcheck: id=At15 rule=CASE when=d_{30}:0,d_{28}:1 via=ADD from=Rod,Port15 -->
$$
P=Y
$$

<!-- fcheck: id=Local15 rule=CASE when=d_{30}:0,d_{28}:1 via=ADD from=FlowName,Flow15 -->
$$
R=F_{15}+(1-d_{29})*q_{15}
$$

<!-- fcheck: id=At16 rule=CASE when=d_{32}:0,d_{30}:1 via=ADD from=Rod,Port16 -->
$$
P=Y
$$

<!-- fcheck: id=Local16 rule=CASE when=d_{32}:0,d_{30}:1 via=ADD from=FlowName,Flow16 -->
$$
R=F_{16}+(1-d_{31})*q_{16}
$$

<!-- fcheck: id=At17 rule=CASE when=d_{34}:0,d_{32}:1 via=ADD from=Rod,Port17 -->
$$
P=Y
$$

<!-- fcheck: id=Local17 rule=CASE when=d_{34}:0,d_{32}:1 via=ADD from=FlowName,Flow17 -->
$$
R=F_{17}+(1-d_{33})*q_{17}
$$

<!-- fcheck: id=At18 rule=CASE when=d_{36}:0,d_{34}:1 via=ADD from=Rod,Port18 -->
$$
P=Y
$$

<!-- fcheck: id=Local18 rule=CASE when=d_{36}:0,d_{34}:1 via=ADD from=FlowName,Flow18 -->
$$
R=F_{18}+(1-d_{35})*q_{18}
$$

<!-- fcheck: id=At19 rule=CASE when=d_{38}:0,d_{36}:1 via=ADD from=Rod,Port19 -->
$$
P=Y
$$

<!-- fcheck: id=Local19 rule=CASE when=d_{38}:0,d_{36}:1 via=ADD from=FlowName,Flow19 -->
$$
R=F_{19}+(1-d_{37})*q_{19}
$$

<!-- fcheck: id=At20 rule=CASE when=d_{40}:0,d_{38}:1 via=ADD from=Rod,Port20 -->
$$
P=Y
$$

<!-- fcheck: id=Local20 rule=CASE when=d_{40}:0,d_{38}:1 via=ADD from=FlowName,Flow20 -->
$$
R=F_{20}+(1-d_{39})*q_{20}
$$

<!-- fcheck: id=At21 rule=CASE when=d_{42}:0,d_{40}:1 via=ADD from=Rod,Port21 -->
$$
P=Y
$$

<!-- fcheck: id=Local21 rule=CASE when=d_{42}:0,d_{40}:1 via=ADD from=FlowName,Flow21 -->
$$
R=F_{21}+(1-d_{41})*q_{21}
$$

<!-- fcheck: id=At22 rule=CASE when=d_{44}:0,d_{42}:1 via=ADD from=Rod,Port22 -->
$$
P=Y
$$

<!-- fcheck: id=Local22 rule=CASE when=d_{44}:0,d_{42}:1 via=ADD from=FlowName,Flow22 -->
$$
R=F_{22}+(1-d_{43})*q_{22}
$$

<!-- fcheck: id=At23 rule=CASE when=d_{46}:0,d_{44}:1 via=ADD from=Rod,Port23 -->
$$
P=Y
$$

<!-- fcheck: id=Local23 rule=CASE when=d_{46}:0,d_{44}:1 via=ADD from=FlowName,Flow23 -->
$$
R=F_{23}+(1-d_{45})*q_{23}
$$

<!-- fcheck: id=At24 rule=CASE when=d_{48}:0,d_{46}:1 via=ADD from=Rod,End -->
$$
P=Y
$$

<!-- fcheck: id=Local24 rule=CASE when=d_{48}:0,d_{46}:1 via=ADD from=FlowName,Flow24 -->
$$
R=F_{24}+(1-d_{47})*q_{24}
$$

<!-- fcheck: id=AtEnd rule=CASE when=d_{48}:1 from=Rod -->
$$
P=Y
$$

<!-- fcheck: id=LocalEnd rule=CASE when=d_{48}:1 from=FlowName -->
$$
R=B
$$

<!-- fcheck: id=Bottom rule=MERGE over=all from=At1,At2,At3,At4,At5,At6,At7,At8,At9,At10,At11,At12,At13,At14,At15,At16,At17,At18,At19,At20,At21,At22,At23,At24,AtEnd -->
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

<!-- fcheck: id=Direct7 rule=SUB from=Side7,Bottom -->
$$
P-d_{13}*J=X_{7}
$$

<!-- fcheck: id=Expanded7 rule=SUBST from=Direct7 using=Jump -->
$$
P-d_{13}*(U-V+h)=X_{7}
$$

<!-- fcheck: id=Compare7 rule=ALGEBRA from=Expanded7 -->
$$
P-U+(1-d_{13})*U+d_{13}*V=X_{7}+d_{13}*h
$$

<!-- fcheck: id=Direct8 rule=SUB from=Side8,Bottom -->
$$
P-d_{15}*J=X_{8}
$$

<!-- fcheck: id=Expanded8 rule=SUBST from=Direct8 using=Jump -->
$$
P-d_{15}*(U-V+h)=X_{8}
$$

<!-- fcheck: id=Compare8 rule=ALGEBRA from=Expanded8 -->
$$
P-U+(1-d_{15})*U+d_{15}*V=X_{8}+d_{15}*h
$$

<!-- fcheck: id=Direct9 rule=SUB from=Side9,Bottom -->
$$
P-d_{17}*J=X_{9}
$$

<!-- fcheck: id=Expanded9 rule=SUBST from=Direct9 using=Jump -->
$$
P-d_{17}*(U-V+h)=X_{9}
$$

<!-- fcheck: id=Compare9 rule=ALGEBRA from=Expanded9 -->
$$
P-U+(1-d_{17})*U+d_{17}*V=X_{9}+d_{17}*h
$$

<!-- fcheck: id=Direct10 rule=SUB from=Side10,Bottom -->
$$
P-d_{19}*J=X_{10}
$$

<!-- fcheck: id=Expanded10 rule=SUBST from=Direct10 using=Jump -->
$$
P-d_{19}*(U-V+h)=X_{10}
$$

<!-- fcheck: id=Compare10 rule=ALGEBRA from=Expanded10 -->
$$
P-U+(1-d_{19})*U+d_{19}*V=X_{10}+d_{19}*h
$$

<!-- fcheck: id=Direct11 rule=SUB from=Side11,Bottom -->
$$
P-d_{21}*J=X_{11}
$$

<!-- fcheck: id=Expanded11 rule=SUBST from=Direct11 using=Jump -->
$$
P-d_{21}*(U-V+h)=X_{11}
$$

<!-- fcheck: id=Compare11 rule=ALGEBRA from=Expanded11 -->
$$
P-U+(1-d_{21})*U+d_{21}*V=X_{11}+d_{21}*h
$$

<!-- fcheck: id=Direct12 rule=SUB from=Side12,Bottom -->
$$
P-d_{23}*J=X_{12}
$$

<!-- fcheck: id=Expanded12 rule=SUBST from=Direct12 using=Jump -->
$$
P-d_{23}*(U-V+h)=X_{12}
$$

<!-- fcheck: id=Compare12 rule=ALGEBRA from=Expanded12 -->
$$
P-U+(1-d_{23})*U+d_{23}*V=X_{12}+d_{23}*h
$$

<!-- fcheck: id=Direct13 rule=SUB from=Side13,Bottom -->
$$
P-d_{25}*J=X_{13}
$$

<!-- fcheck: id=Expanded13 rule=SUBST from=Direct13 using=Jump -->
$$
P-d_{25}*(U-V+h)=X_{13}
$$

<!-- fcheck: id=Compare13 rule=ALGEBRA from=Expanded13 -->
$$
P-U+(1-d_{25})*U+d_{25}*V=X_{13}+d_{25}*h
$$

<!-- fcheck: id=Direct14 rule=SUB from=Side14,Bottom -->
$$
P-d_{27}*J=X_{14}
$$

<!-- fcheck: id=Expanded14 rule=SUBST from=Direct14 using=Jump -->
$$
P-d_{27}*(U-V+h)=X_{14}
$$

<!-- fcheck: id=Compare14 rule=ALGEBRA from=Expanded14 -->
$$
P-U+(1-d_{27})*U+d_{27}*V=X_{14}+d_{27}*h
$$

<!-- fcheck: id=Direct15 rule=SUB from=Side15,Bottom -->
$$
P-d_{29}*J=X_{15}
$$

<!-- fcheck: id=Expanded15 rule=SUBST from=Direct15 using=Jump -->
$$
P-d_{29}*(U-V+h)=X_{15}
$$

<!-- fcheck: id=Compare15 rule=ALGEBRA from=Expanded15 -->
$$
P-U+(1-d_{29})*U+d_{29}*V=X_{15}+d_{29}*h
$$

<!-- fcheck: id=Direct16 rule=SUB from=Side16,Bottom -->
$$
P-d_{31}*J=X_{16}
$$

<!-- fcheck: id=Expanded16 rule=SUBST from=Direct16 using=Jump -->
$$
P-d_{31}*(U-V+h)=X_{16}
$$

<!-- fcheck: id=Compare16 rule=ALGEBRA from=Expanded16 -->
$$
P-U+(1-d_{31})*U+d_{31}*V=X_{16}+d_{31}*h
$$

<!-- fcheck: id=Direct17 rule=SUB from=Side17,Bottom -->
$$
P-d_{33}*J=X_{17}
$$

<!-- fcheck: id=Expanded17 rule=SUBST from=Direct17 using=Jump -->
$$
P-d_{33}*(U-V+h)=X_{17}
$$

<!-- fcheck: id=Compare17 rule=ALGEBRA from=Expanded17 -->
$$
P-U+(1-d_{33})*U+d_{33}*V=X_{17}+d_{33}*h
$$

<!-- fcheck: id=Direct18 rule=SUB from=Side18,Bottom -->
$$
P-d_{35}*J=X_{18}
$$

<!-- fcheck: id=Expanded18 rule=SUBST from=Direct18 using=Jump -->
$$
P-d_{35}*(U-V+h)=X_{18}
$$

<!-- fcheck: id=Compare18 rule=ALGEBRA from=Expanded18 -->
$$
P-U+(1-d_{35})*U+d_{35}*V=X_{18}+d_{35}*h
$$

<!-- fcheck: id=Direct19 rule=SUB from=Side19,Bottom -->
$$
P-d_{37}*J=X_{19}
$$

<!-- fcheck: id=Expanded19 rule=SUBST from=Direct19 using=Jump -->
$$
P-d_{37}*(U-V+h)=X_{19}
$$

<!-- fcheck: id=Compare19 rule=ALGEBRA from=Expanded19 -->
$$
P-U+(1-d_{37})*U+d_{37}*V=X_{19}+d_{37}*h
$$

<!-- fcheck: id=Direct20 rule=SUB from=Side20,Bottom -->
$$
P-d_{39}*J=X_{20}
$$

<!-- fcheck: id=Expanded20 rule=SUBST from=Direct20 using=Jump -->
$$
P-d_{39}*(U-V+h)=X_{20}
$$

<!-- fcheck: id=Compare20 rule=ALGEBRA from=Expanded20 -->
$$
P-U+(1-d_{39})*U+d_{39}*V=X_{20}+d_{39}*h
$$

<!-- fcheck: id=Direct21 rule=SUB from=Side21,Bottom -->
$$
P-d_{41}*J=X_{21}
$$

<!-- fcheck: id=Expanded21 rule=SUBST from=Direct21 using=Jump -->
$$
P-d_{41}*(U-V+h)=X_{21}
$$

<!-- fcheck: id=Compare21 rule=ALGEBRA from=Expanded21 -->
$$
P-U+(1-d_{41})*U+d_{41}*V=X_{21}+d_{41}*h
$$

<!-- fcheck: id=Direct22 rule=SUB from=Side22,Bottom -->
$$
P-d_{43}*J=X_{22}
$$

<!-- fcheck: id=Expanded22 rule=SUBST from=Direct22 using=Jump -->
$$
P-d_{43}*(U-V+h)=X_{22}
$$

<!-- fcheck: id=Compare22 rule=ALGEBRA from=Expanded22 -->
$$
P-U+(1-d_{43})*U+d_{43}*V=X_{22}+d_{43}*h
$$

<!-- fcheck: id=Direct23 rule=SUB from=Side23,Bottom -->
$$
P-d_{45}*J=X_{23}
$$

<!-- fcheck: id=Expanded23 rule=SUBST from=Direct23 using=Jump -->
$$
P-d_{45}*(U-V+h)=X_{23}
$$

<!-- fcheck: id=Compare23 rule=ALGEBRA from=Expanded23 -->
$$
P-U+(1-d_{45})*U+d_{45}*V=X_{23}+d_{45}*h
$$

<!-- fcheck: id=Direct24 rule=SUB from=Side24,Bottom -->
$$
P-d_{47}*J=X_{24}
$$

<!-- fcheck: id=Expanded24 rule=SUBST from=Direct24 using=Jump -->
$$
P-d_{47}*(U-V+h)=X_{24}
$$

<!-- fcheck: id=Compare24 rule=ALGEBRA from=Expanded24 -->
$$
P-U+(1-d_{47})*U+d_{47}*V=X_{24}+d_{47}*h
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
-(B+q_{1}+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-1*Q)+(B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{2}*Q)+q_{1}=1*(1-d_{2})*Q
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
-(B+q_{2}+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{2}*Q)+(B+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{4}*Q)+q_{2}=d_{2}*(1-d_{4})*Q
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
-(B+q_{3}+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{4}*Q)+(B+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{6}*Q)+q_{3}=d_{4}*(1-d_{6})*Q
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
-(B+q_{4}+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{6}*Q)+(B+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{8}*Q)+q_{4}=d_{6}*(1-d_{8})*Q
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
-(B+q_{5}+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{8}*Q)+(B+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{10}*Q)+q_{5}=d_{8}*(1-d_{10})*Q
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
-(B+q_{6}+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{10}*Q)+(B+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{12}*Q)+q_{6}=d_{10}*(1-d_{12})*Q
$$

<!-- fcheck: id=RecoverL7 rule=ALGEBRA -->
$$
(P-d_{13}*J)+d_{13}*(1-d_{14})*J=(P-d_{14}*J)
$$

<!-- fcheck: id=RecoverT7 rule=ALGEBRA -->
$$
(P-d_{13}*J)=(P-d_{12}*J)+d_{12}*(1-d_{13})*J
$$

<!-- fcheck: id=RecoverC7 rule=ALGEBRA -->
$$
-(B+q_{7}+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{12}*Q)+(B+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{14}*Q)+q_{7}=d_{12}*(1-d_{14})*Q
$$

<!-- fcheck: id=RecoverL8 rule=ALGEBRA -->
$$
(P-d_{15}*J)+d_{15}*(1-d_{16})*J=(P-d_{16}*J)
$$

<!-- fcheck: id=RecoverT8 rule=ALGEBRA -->
$$
(P-d_{15}*J)=(P-d_{14}*J)+d_{14}*(1-d_{15})*J
$$

<!-- fcheck: id=RecoverC8 rule=ALGEBRA -->
$$
-(B+q_{8}+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{14}*Q)+(B+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{16}*Q)+q_{8}=d_{14}*(1-d_{16})*Q
$$

<!-- fcheck: id=RecoverL9 rule=ALGEBRA -->
$$
(P-d_{17}*J)+d_{17}*(1-d_{18})*J=(P-d_{18}*J)
$$

<!-- fcheck: id=RecoverT9 rule=ALGEBRA -->
$$
(P-d_{17}*J)=(P-d_{16}*J)+d_{16}*(1-d_{17})*J
$$

<!-- fcheck: id=RecoverC9 rule=ALGEBRA -->
$$
-(B+q_{9}+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{16}*Q)+(B+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{18}*Q)+q_{9}=d_{16}*(1-d_{18})*Q
$$

<!-- fcheck: id=RecoverL10 rule=ALGEBRA -->
$$
(P-d_{19}*J)+d_{19}*(1-d_{20})*J=(P-d_{20}*J)
$$

<!-- fcheck: id=RecoverT10 rule=ALGEBRA -->
$$
(P-d_{19}*J)=(P-d_{18}*J)+d_{18}*(1-d_{19})*J
$$

<!-- fcheck: id=RecoverC10 rule=ALGEBRA -->
$$
-(B+q_{10}+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{18}*Q)+(B+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{20}*Q)+q_{10}=d_{18}*(1-d_{20})*Q
$$

<!-- fcheck: id=RecoverL11 rule=ALGEBRA -->
$$
(P-d_{21}*J)+d_{21}*(1-d_{22})*J=(P-d_{22}*J)
$$

<!-- fcheck: id=RecoverT11 rule=ALGEBRA -->
$$
(P-d_{21}*J)=(P-d_{20}*J)+d_{20}*(1-d_{21})*J
$$

<!-- fcheck: id=RecoverC11 rule=ALGEBRA -->
$$
-(B+q_{11}+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{20}*Q)+(B+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{22}*Q)+q_{11}=d_{20}*(1-d_{22})*Q
$$

<!-- fcheck: id=RecoverL12 rule=ALGEBRA -->
$$
(P-d_{23}*J)+d_{23}*(1-d_{24})*J=(P-d_{24}*J)
$$

<!-- fcheck: id=RecoverT12 rule=ALGEBRA -->
$$
(P-d_{23}*J)=(P-d_{22}*J)+d_{22}*(1-d_{23})*J
$$

<!-- fcheck: id=RecoverC12 rule=ALGEBRA -->
$$
-(B+q_{12}+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{22}*Q)+(B+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{24}*Q)+q_{12}=d_{22}*(1-d_{24})*Q
$$

<!-- fcheck: id=RecoverL13 rule=ALGEBRA -->
$$
(P-d_{25}*J)+d_{25}*(1-d_{26})*J=(P-d_{26}*J)
$$

<!-- fcheck: id=RecoverT13 rule=ALGEBRA -->
$$
(P-d_{25}*J)=(P-d_{24}*J)+d_{24}*(1-d_{25})*J
$$

<!-- fcheck: id=RecoverC13 rule=ALGEBRA -->
$$
-(B+q_{13}+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{24}*Q)+(B+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{26}*Q)+q_{13}=d_{24}*(1-d_{26})*Q
$$

<!-- fcheck: id=RecoverL14 rule=ALGEBRA -->
$$
(P-d_{27}*J)+d_{27}*(1-d_{28})*J=(P-d_{28}*J)
$$

<!-- fcheck: id=RecoverT14 rule=ALGEBRA -->
$$
(P-d_{27}*J)=(P-d_{26}*J)+d_{26}*(1-d_{27})*J
$$

<!-- fcheck: id=RecoverC14 rule=ALGEBRA -->
$$
-(B+q_{14}+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{26}*Q)+(B+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{28}*Q)+q_{14}=d_{26}*(1-d_{28})*Q
$$

<!-- fcheck: id=RecoverL15 rule=ALGEBRA -->
$$
(P-d_{29}*J)+d_{29}*(1-d_{30})*J=(P-d_{30}*J)
$$

<!-- fcheck: id=RecoverT15 rule=ALGEBRA -->
$$
(P-d_{29}*J)=(P-d_{28}*J)+d_{28}*(1-d_{29})*J
$$

<!-- fcheck: id=RecoverC15 rule=ALGEBRA -->
$$
-(B+q_{15}+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{28}*Q)+(B+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{30}*Q)+q_{15}=d_{28}*(1-d_{30})*Q
$$

<!-- fcheck: id=RecoverL16 rule=ALGEBRA -->
$$
(P-d_{31}*J)+d_{31}*(1-d_{32})*J=(P-d_{32}*J)
$$

<!-- fcheck: id=RecoverT16 rule=ALGEBRA -->
$$
(P-d_{31}*J)=(P-d_{30}*J)+d_{30}*(1-d_{31})*J
$$

<!-- fcheck: id=RecoverC16 rule=ALGEBRA -->
$$
-(B+q_{16}+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{30}*Q)+(B+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{32}*Q)+q_{16}=d_{30}*(1-d_{32})*Q
$$

<!-- fcheck: id=RecoverL17 rule=ALGEBRA -->
$$
(P-d_{33}*J)+d_{33}*(1-d_{34})*J=(P-d_{34}*J)
$$

<!-- fcheck: id=RecoverT17 rule=ALGEBRA -->
$$
(P-d_{33}*J)=(P-d_{32}*J)+d_{32}*(1-d_{33})*J
$$

<!-- fcheck: id=RecoverC17 rule=ALGEBRA -->
$$
-(B+q_{17}+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{32}*Q)+(B+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{34}*Q)+q_{17}=d_{32}*(1-d_{34})*Q
$$

<!-- fcheck: id=RecoverL18 rule=ALGEBRA -->
$$
(P-d_{35}*J)+d_{35}*(1-d_{36})*J=(P-d_{36}*J)
$$

<!-- fcheck: id=RecoverT18 rule=ALGEBRA -->
$$
(P-d_{35}*J)=(P-d_{34}*J)+d_{34}*(1-d_{35})*J
$$

<!-- fcheck: id=RecoverC18 rule=ALGEBRA -->
$$
-(B+q_{18}+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{34}*Q)+(B+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{36}*Q)+q_{18}=d_{34}*(1-d_{36})*Q
$$

<!-- fcheck: id=RecoverL19 rule=ALGEBRA -->
$$
(P-d_{37}*J)+d_{37}*(1-d_{38})*J=(P-d_{38}*J)
$$

<!-- fcheck: id=RecoverT19 rule=ALGEBRA -->
$$
(P-d_{37}*J)=(P-d_{36}*J)+d_{36}*(1-d_{37})*J
$$

<!-- fcheck: id=RecoverC19 rule=ALGEBRA -->
$$
-(B+q_{19}+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{36}*Q)+(B+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{38}*Q)+q_{19}=d_{36}*(1-d_{38})*Q
$$

<!-- fcheck: id=RecoverL20 rule=ALGEBRA -->
$$
(P-d_{39}*J)+d_{39}*(1-d_{40})*J=(P-d_{40}*J)
$$

<!-- fcheck: id=RecoverT20 rule=ALGEBRA -->
$$
(P-d_{39}*J)=(P-d_{38}*J)+d_{38}*(1-d_{39})*J
$$

<!-- fcheck: id=RecoverC20 rule=ALGEBRA -->
$$
-(B+q_{20}+q_{21}+q_{22}+q_{23}+q_{24}-d_{38}*Q)+(B+q_{21}+q_{22}+q_{23}+q_{24}-d_{40}*Q)+q_{20}=d_{38}*(1-d_{40})*Q
$$

<!-- fcheck: id=RecoverL21 rule=ALGEBRA -->
$$
(P-d_{41}*J)+d_{41}*(1-d_{42})*J=(P-d_{42}*J)
$$

<!-- fcheck: id=RecoverT21 rule=ALGEBRA -->
$$
(P-d_{41}*J)=(P-d_{40}*J)+d_{40}*(1-d_{41})*J
$$

<!-- fcheck: id=RecoverC21 rule=ALGEBRA -->
$$
-(B+q_{21}+q_{22}+q_{23}+q_{24}-d_{40}*Q)+(B+q_{22}+q_{23}+q_{24}-d_{42}*Q)+q_{21}=d_{40}*(1-d_{42})*Q
$$

<!-- fcheck: id=RecoverL22 rule=ALGEBRA -->
$$
(P-d_{43}*J)+d_{43}*(1-d_{44})*J=(P-d_{44}*J)
$$

<!-- fcheck: id=RecoverT22 rule=ALGEBRA -->
$$
(P-d_{43}*J)=(P-d_{42}*J)+d_{42}*(1-d_{43})*J
$$

<!-- fcheck: id=RecoverC22 rule=ALGEBRA -->
$$
-(B+q_{22}+q_{23}+q_{24}-d_{42}*Q)+(B+q_{23}+q_{24}-d_{44}*Q)+q_{22}=d_{42}*(1-d_{44})*Q
$$

<!-- fcheck: id=RecoverL23 rule=ALGEBRA -->
$$
(P-d_{45}*J)+d_{45}*(1-d_{46})*J=(P-d_{46}*J)
$$

<!-- fcheck: id=RecoverT23 rule=ALGEBRA -->
$$
(P-d_{45}*J)=(P-d_{44}*J)+d_{44}*(1-d_{45})*J
$$

<!-- fcheck: id=RecoverC23 rule=ALGEBRA -->
$$
-(B+q_{23}+q_{24}-d_{44}*Q)+(B+q_{24}-d_{46}*Q)+q_{23}=d_{44}*(1-d_{46})*Q
$$

<!-- fcheck: id=RecoverL24 rule=ALGEBRA -->
$$
(P-d_{47}*J)+d_{47}*(1-d_{48})*J=(P-d_{48}*J)
$$

<!-- fcheck: id=RecoverT24 rule=ALGEBRA -->
$$
(P-d_{47}*J)=(P-d_{46}*J)+d_{46}*(1-d_{47})*J
$$

<!-- fcheck: id=RecoverC24 rule=ALGEBRA -->
$$
-(B+q_{24}-d_{46}*Q)+(B-d_{48}*Q)+q_{24}=d_{46}*(1-d_{48})*Q
$$

<!-- fcheck: id=RecoverEnd rule=ALGEBRA -->
$$
(P-d_{48}*J)+d_{48}*J=P
$$

<!-- fcheck: id=RecoverTail rule=ALGEBRA -->
$$
-(B-d_{48}*Q)+B=d_{48}*Q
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
(P-d_{14}*J) & d_{14}=0,d_{12}=1\\
(P-d_{16}*J) & d_{16}=0,d_{14}=1\\
(P-d_{18}*J) & d_{18}=0,d_{16}=1\\
(P-d_{20}*J) & d_{20}=0,d_{18}=1\\
(P-d_{22}*J) & d_{22}=0,d_{20}=1\\
(P-d_{24}*J) & d_{24}=0,d_{22}=1\\
(P-d_{26}*J) & d_{26}=0,d_{24}=1\\
(P-d_{28}*J) & d_{28}=0,d_{26}=1\\
(P-d_{30}*J) & d_{30}=0,d_{28}=1\\
(P-d_{32}*J) & d_{32}=0,d_{30}=1\\
(P-d_{34}*J) & d_{34}=0,d_{32}=1\\
(P-d_{36}*J) & d_{36}=0,d_{34}=1\\
(P-d_{38}*J) & d_{38}=0,d_{36}=1\\
(P-d_{40}*J) & d_{40}=0,d_{38}=1\\
(P-d_{42}*J) & d_{42}=0,d_{40}=1\\
(P-d_{44}*J) & d_{44}=0,d_{42}=1\\
(P-d_{46}*J) & d_{46}=0,d_{44}=1\\
(P-d_{48}*J) & d_{48}=0,d_{46}=1\\
P & d_{48}=1
\end{cases}
$$
