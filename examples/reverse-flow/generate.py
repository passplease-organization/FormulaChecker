from pathlib import Path

C=['# 倒流核验条件','各模块同名量按章节独立理解。底部用原支路作为输入。侧孔算例单独用带下标的压力和能量。全收缩段仅比对恒等式，不引用其他模块方程。']
P=['# 倒流推导核验','将符号函数简记为 $s_1,s_2$，对应两端流量的符号。分支选择由人工转写。']
def block(i,r,s):
    return f'<!-- fcheck: id={i} rule={r} -->\n$$\n{s}\n$$'
def step(i,s,r='ALGEBRA'):
    P.append(block(i,r,s))
def decl(dim,names):
    for x in names.split(): C.append(block('D'+str(len(C)),'DECLARE dim='+dim,x))
def ax(i,s): C.append(block(i,'AXIOM',s))
def save(name,lines): Path(name+'.md').write_text('\n\n'.join(lines)+'\n')
C.append('## 符号与非零条件\n\n$B$ 为收缩面积，$L$ 为探入长度，$u,v,w$ 分别是收缩段上下突变及棒端损失，$h_1,h_2$ 为底部两支路损失。')
decl('L^2','S A A_2 A_s B')
decl('L','H L H_1 H_2')
decl('LT^-2','g')
decl('ML^-1T^-2','p p_1 p_2 p_s p_a p_b p_c')
decl('ML^-3',r'\rho')
decl('L^3T^-1','Q Q_1 Q_2 Q_s R')
decl('1','s_1 s_2')
decl('L^2T^-2','h_1 h_2 u v w E_a E_b E_s E_d E_u E_1 E_2 h_a h_b h_c')
for i,x in enumerate([r'\rho','S','A_2','A_s','S-A','B']):
    C.append(block('N'+str(i),'NONZERO',x+r'\ne 0'))
C.append('## 底部探入工况的两条支路关系')
def pressure(x): return r'\frac{p'+x+r'}{\rho}'
def kinetic(q,t): return r'\frac{'+q+'^2}{2'+t+'^2}'
a=pressure('')
x,y=[kinetic(q,'S') for q in ['Q_1','Q_2']]
c=pressure('_1')+'+'+kinetic('Q_1','(S-A)')
d=pressure('_2')+'+'+kinetic('Q_2','A_2')
ax('Top',a+'+'+x+'+g*(H-L)='+c+'+g H+s_1 h_1')
ax('Bot',a+'+'+y+'+g*(H-L)='+d+'+s_2 h_2')
P.append('## 一、底部探入后消去棒端压力\n\n从上支路解出压力项，替换下支路中的相同结构，最后移项。')
rhs=c+'+g H+s_1 h_1-'+x+'-g*(H-L)'
step('B1',a+'='+rhs,'ALGEBRA from=Top')
step('B2',rhs+'+'+y+'+g*(H-L)='+d+'+s_2 h_2','SUBST from=Bot using=B1')
step('B3',c+r'+g H+s_1 h_1+\frac{Q_2^2-Q_1^2}{2S^2}='+d+'+s_2 h_2','ALGEBRA from=B2')
P.append('## 二、侧孔局部连续性\n\n按上端、侧孔、下端的占据状态展开。左侧是三个局部流量之和，右侧是模块连续方程左减右。')
for i,j,k in [(0,0,0),(1,0,0),(1,1,0),(1,1,1)]:
    step(f'S{i}{j}{k}',f'(Q_1-{i}*(1-{j})*Q)+(Q_2-{j}*(1-{k})*Q)+Q_s=Q_1+Q_2+Q_s-{i}*(1-{k})*Q')
P.append('## 三、全收缩段\n\n先核验流量平方，再核验下支路残差减上支路残差等于统一方程残差。这里 $H$ 表示模块高度。')
for i in [0,1]:
    step('F'+str(i),f'((1-{i})*Q_2-{i}*Q_1)^2=(1-{i})*Q_2^2+{i}*Q_1^2')
for i,j,t,r in [(0,0,'S','s_2 u+s_2 v'),(1,0,'B','-s_1 u+s_2 v'),(1,1,'S','-s_1 u-s_1 v')]:
    P.append(f'### 棒端在模块内，两个突变截面占据状态为 {i}{j}\n\n完整面积取 '+t+'。已过截面的向下流量符号取 $-s_1$，未过截面取 $s_2$。')
    top=a+'+'+kinetic('Q_1',t)+'-('+c+f'+g L+s_1*(w+{i}*u+{j}*v))'
    bot=a+'+'+kinetic('Q_2',t)+r'+g*(H-L)-(\frac{p_2}{\rho}+'+y+f'+s_2*((1-{i})*u+(1-{j})*v))'
    unified=c+r'+g H+s_1 w+\frac{Q_2^2-Q_1^2}{2'+t+r'^2}-(\frac{p_2}{\rho}+'+y+'+('+r+'))'
    step(f'R{i}{j}',f'({bot})-\n({top})\n={unified}')
P.append('## 四、倒流示例\n\n按同一单位依次核对总连续性、向下流量、向上流量、三通上端及三通平衡。')
for i,s in enumerate(['6+1-3=4','1+(-3)=-2','4-(-2)=6','6-4=2','2+1-3=0']):
    step('V'+str(i),s)
C.append('## 侧孔流入算例\n\n$p_a,p_b,p_c$ 为本例上端、下端、棒端压力。$E_a,E_b$ 为三通上下局部能量，$E_d,E_u$ 为棒端下、上支路能量。$R$ 代表向下净流量。$h_a,h_b,h_c$ 为两条三通路径及棒端损失。')
for i,s in zip(['Ta','Tb','Tc','Linka','Linkb'],['E_s=E_a+h_a','E_s=E_b+h_b','E_u=E_1+h_c','E_a=E_d','E_b=E_2']):ax(i,s)
es=pressure('_s')+'+'+kinetic('Q_s','A_s')+'+g H_2'
ed=pressure('_c')+'+'+kinetic('R','S')+'+g*(H_1+H_2-L)'
eu=pressure('_c')+'+'+kinetic('(Q-R)','S')+'+g*(H_1+H_2-L)'
e1=pressure('_a')+'+'+kinetic('Q_1','(S-A)')+'+g*(H_1+H_2)'
e2=pressure('_b')+'+'+y
for name,expr in zip('sdu12',[es,ed,eu,e1,e2]):ax('Energy'+name,'E_'+name+'='+expr)
P.append('## 五、侧孔流入、上下流出时的三条能量式\n\n先代入几何连接，再展开能量项。最后一式消去共同高程。')
step('T1','E_s=E_d+h_a','SUBST from=Ta using=Linka')
step('T2','E_s=E_2+h_b','SUBST from=Tb using=Linkb')
step('T3',es+'='+ed+'+h_a','SUBST from=T1 using=Energys,Energyd')
step('T4',es+'='+e2+'+h_b','SUBST from=T2 using=Energys,Energy2')
step('T5',eu+'='+e1+'+h_c','SUBST from=Tc using=Energyu,Energy1')
step('T6',eu.split('+g')[0]+'='+e1.split('+g')[0]+'+g L+h_c','ALGEBRA from=T5')
save('conditions',C)
save('proof',P)
save('original-expression',['# 原文符号函数兼容性探测',block('Raw','ALGEBRA from=Bot',a+'+'+y+'+g*(H-L)='+d+r'+\operatorname{sgn}(Q_2)h_2')])
