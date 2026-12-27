# 倒流推导实测报告

使用未修改的 fcheck 0.2.0，运行目录为本目录。

~~~sh

python3 ../../fcheck.py check proof.md

python3 review.py

~~~

## 命令行实测

- 转写推导（proof.md）退出码 0，VERIFIED  

- 直接保留符号函数（original-expression.md）退出码 2，PARSE_ERROR Raw 未声明的符号或不支持的命令 \operatorname

- 两种参考速度的恒等性（reference-velocity.md）退出码 1，INVALID_STEP Speed 等式两侧之差与依据不一致

- 故意将 Q_2^2-Q_1^2 改为 Q_1^2-Q_2^2（counterexample-b3.md）退出码 1，INVALID_STEP B3 等式两侧之差与依据不一致

- 故意将 Q_1-1 改为 Q_1+1（counterexample-s100.md）退出码 1，INVALID_STEP S100 等式两侧之差与依据不一致

- 故意将 -s_1 u+s_2 v 改为 s_1 u+s_2 v（counterexample-r10.md）退出码 1，INVALID_STEP R10 等式两侧之差与依据不一致

- 故意将 =-2 改为 =2（counterexample-v1.md）退出码 1，INVALID_STEP V1 等式两侧之差与依据不一致

- 故意将 +g L 改为 -g L（counterexample-t6.md）退出码 1，INVALID_STEP T6 等式两侧之差与依据不一致

## 覆盖范围

共 23 步，ALGEBRA 17 步，SUBST 6 步。

仅核验转写后的恒等式和代入。符号函数取值、几何分支和三通路径由人工选定。输入的能量关系与经验损失系数没有被证明。未覆盖零流量切换、全部三通工况或求解器收敛性。

## 通过的步骤

B1 第10行 ALGEBRA

~~~latex
\frac{p}{\rho}=\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1-\frac{Q_1^2}{2S^2}-g*(H-L)
~~~

B2 第15行 SUBST

~~~latex
\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1-\frac{Q_1^2}{2S^2}-g*(H-L)+\frac{Q_2^2}{2S^2}+g*(H-L)=\frac{p_2}{\rho}+\frac{Q_2^2}{2A_2^2}+s_2 h_2
~~~

B3 第20行 ALGEBRA

~~~latex
\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 h_1+\frac{Q_2^2-Q_1^2}{2S^2}=\frac{p_2}{\rho}+\frac{Q_2^2}{2A_2^2}+s_2 h_2
~~~

S000 第29行 ALGEBRA

~~~latex
(Q_1-0*(1-0)*Q)+(Q_2-0*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-0*(1-0)*Q
~~~

S100 第34行 ALGEBRA

~~~latex
(Q_1-1*(1-0)*Q)+(Q_2-0*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-0)*Q
~~~

S110 第39行 ALGEBRA

~~~latex
(Q_1-1*(1-1)*Q)+(Q_2-1*(1-0)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-0)*Q
~~~

S111 第44行 ALGEBRA

~~~latex
(Q_1-1*(1-1)*Q)+(Q_2-1*(1-1)*Q)+Q_s=Q_1+Q_2+Q_s-1*(1-1)*Q
~~~

F0 第53行 ALGEBRA

~~~latex
((1-0)*Q_2-0*Q_1)^2=(1-0)*Q_2^2+0*Q_1^2
~~~

F1 第58行 ALGEBRA

~~~latex
((1-1)*Q_2-1*Q_1)^2=(1-1)*Q_2^2+1*Q_1^2
~~~

R00 第67行 ALGEBRA

~~~latex
(\frac{p}{\rho}+\frac{Q_2^2}{2S^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-0)*u+(1-0)*v)))- (\frac{p}{\rho}+\frac{Q_1^2}{2S^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+0*u+0*v))) =\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2S^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(s_2 u+s_2 v))
~~~

R10 第78行 ALGEBRA

~~~latex
(\frac{p}{\rho}+\frac{Q_2^2}{2B^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-1)*u+(1-0)*v)))- (\frac{p}{\rho}+\frac{Q_1^2}{2B^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+1*u+0*v))) =\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2B^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(-s_1 u+s_2 v))
~~~

R11 第89行 ALGEBRA

~~~latex
(\frac{p}{\rho}+\frac{Q_2^2}{2S^2}+g*(H-L)-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+s_2*((1-1)*u+(1-1)*v)))- (\frac{p}{\rho}+\frac{Q_1^2}{2S^2}-(\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+s_1*(w+1*u+1*v))) =\frac{p_1}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2S^2}-(\frac{p_2}{\rho}+\frac{Q_2^2}{2S^2}+(-s_1 u-s_1 v))
~~~

V0 第100行 ALGEBRA

~~~latex
6+1-3=4
~~~

V1 第105行 ALGEBRA

~~~latex
1+(-3)=-2
~~~

V2 第110行 ALGEBRA

~~~latex
4-(-2)=6
~~~

V3 第115行 ALGEBRA

~~~latex
6-4=2
~~~

V4 第120行 ALGEBRA

~~~latex
2+1-3=0
~~~

T1 第129行 SUBST

~~~latex
E_s=E_d+h_a
~~~

T2 第134行 SUBST

~~~latex
E_s=E_2+h_b
~~~

T3 第139行 SUBST

~~~latex
\frac{p_s}{\rho}+\frac{Q_s^2}{2A_s^2}+g H_2=\frac{p_c}{\rho}+\frac{R^2}{2S^2}+g*(H_1+H_2-L)+h_a
~~~

T4 第144行 SUBST

~~~latex
\frac{p_s}{\rho}+\frac{Q_s^2}{2A_s^2}+g H_2=\frac{p_b}{\rho}+\frac{Q_2^2}{2S^2}+h_b
~~~

T5 第149行 SUBST

~~~latex
\frac{p_c}{\rho}+\frac{(Q-R)^2}{2S^2}+g*(H_1+H_2-L)=\frac{p_a}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g*(H_1+H_2)+h_c
~~~

T6 第154行 ALGEBRA

~~~latex
\frac{p_c}{\rho}+\frac{(Q-R)^2}{2S^2}=\frac{p_a}{\rho}+\frac{Q_1^2}{2(S-A)^2}+g L+h_c
~~~
