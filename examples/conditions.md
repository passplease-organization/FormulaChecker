# 演示条件（所有量均无量纲）

<!-- fcheck: id=C1 rule=DECLARE dim=1 -->
$$
x
$$
<!-- fcheck: id=C2 rule=DECLARE dim=1 -->
$$
y
$$
<!-- fcheck: id=C3 rule=DECLARE dim=1 -->
$$
z
$$
<!-- fcheck: id=C4 rule=DECLARE kind=func dim=1 arg=1 -->
$$
f
$$
<!-- fcheck: id=C5 rule=DECLARE kind=func dim=1 arg=1 -->
$$
g
$$
<!-- fcheck: id=C6 rule=DECLARE kind=independent dim=1 -->
$$
h
$$
<!-- fcheck: id=C7 rule=DECLARE kind=derived dim=1 -->
$$
u
$$
<!-- fcheck: id=C8 rule=NONZERO -->
$$
f(y)\ne 0
$$
<!-- fcheck: id=E1 rule=AXIOM -->
$$
x=f(y)^2+3f(y)+\frac{1}{f(y)}
$$
<!-- fcheck: id=E2 rule=AXIOM -->
$$
f(y)=g(z)
$$
