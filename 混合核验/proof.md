# 局部流向独立、全局方向共用的混合推导

同时展开两个方向。输入条件中的分段已经自动触发展开，这里显式列出作用域。

<!-- fcheck: id=Directions rule=SPLIT -->
$$
Q,q_i
$$

## 一、任取第 i 个区段

每个局部方向都要覆盖全局流量的三种工况。

<!-- fcheck: id=Back rule=CASE when=q_i:-1 range=1..k from=Path -->
$$
E_{i-1}-E_i=\sgn(Q)*w_i-h_i
$$
<!-- fcheck: id=Still rule=CASE when=q_i:0 range=1..k from=Path -->
$$
E_{i-1}-E_i=\sgn(Q)*w_i
$$
<!-- fcheck: id=Forward rule=CASE when=q_i:1 range=1..k from=Path -->
$$
E_{i-1}-E_i=\sgn(Q)*w_i+h_i
$$

合并局部方向，保留全局方向。

<!-- fcheck: id=Local rule=MERGE over=q_i range=1..k from=Back,Still,Forward -->
$$
E_{i-1}-E_i=\sgn(Q)*w_i+\sgn(q_i)*h_i
$$

## 二、在各个全局方向下分别对任意 k 段求和

<!-- fcheck: id=Neg rule=CASE when=Q:-1 via=SUM from=Local -->
$$
E_0-E_k=-\sum_{i=1}^{k}(w_i)+\sum_{i=1}^{k}(\sgn(q_i)*h_i)
$$
<!-- fcheck: id=Zero rule=CASE when=Q:0 via=SUM from=Local -->
$$
E_0-E_k=\sum_{i=1}^{k}(\sgn(q_i)*h_i)
$$
<!-- fcheck: id=Pos rule=CASE when=Q:1 via=SUM from=Local -->
$$
E_0-E_k=\sum_{i=1}^{k}(w_i)+\sum_{i=1}^{k}(\sgn(q_i)*h_i)
$$

## 三、合并全部工况

<!-- fcheck: id=All rule=MERGE over=all from=Neg,Zero,Pos -->
$$
E_0-E_k=\operatorname{sgn}(Q)*\sum_{i=1}^{k}(w_i)+\sum_{i=1}^{k}(\operatorname{sgn}(q_i)*h_i)
$$

## 四、重新引用结论，检查末段拆分及 k 等于一时的空和

<!-- fcheck: id=Reopen rule=ALGEBRA from=All -->
$$
E_0-E_k=\sgn(Q)*\sum_{j=1}^{k}(w_j)+\sum_{j=1}^{k-1}(\sgn(q_j)*h_j)+\sgn(q_k)*h_k
$$
