# 结构替换与形式截断

将 E1 中三处相同结构一起替换。

<!-- fcheck: id=E3 rule=SUBST from=E1 using=E2 -->
$$
x=g(z)^2+3g(z)
+\frac{1}{g(z)}
$$

定义扰动多项式并展开。

<!-- fcheck: id=E4 rule=DEFINE -->
$$
u\overset{\mathrm{def}}{=}(1+h)^2
$$
<!-- fcheck: id=E5 rule=ALGEBRA from=E4 -->
$$
u=1+2h+h^2
$$

仅保留总次数小于二的项。

<!-- fcheck: id=E6 rule=TRUNCATE from=E5 -->
$$
u\overset{\operatorname{drop}_{\ge 2}(h)}{=}1+2h
$$

独立核验导数。

<!-- fcheck: id=E7 rule=DIFF -->
$$
\frac{\mathrm{d}}{\mathrm{d}h}((1+h)^2)=2+2h
$$
