"""生成固定孔数的独立核验文档，不改动项目原公式。"""
from pathlib import Path
import sys

def block(doc,i,r,s):
    doc.append(f'<!-- fcheck: id={i} rule={r} -->\n$$\n{s}\n$$')

def generate(n):
    assert 1<=n<=24
    root=Path(__file__).parent/f'ports-{n}'
    root.mkdir(exist_ok=True)
    C=[f'# {n} 孔子结构输入','符号映射与适用范围见上级目录说明。编号从上到下。']
    P=['# 由局部接口推出整体方程并反向检查','## 流量与能量修正项']
    def b(i,r,s):block(P,i,r,s)
    def ax(i,s):block(C,i,'AXIOM',s)
    def v(x,i):return x+'_{'+str(i)+'}'
    d=['1']+[v('d',i) for i in range(1,2*n+1)]
    E=[v('E',i) for i in range(n+1)]
    F=[v('F',i) for i in range(n+1)]
    X=['']+[v('X',i) for i in range(1,n+1)]
    q=['']+[v('q',i) for i in range(1,n+1)]
    I=range(1,n+1)
    for dim,names in [('1',d[1:]),('L^2T^-2',E+X[1:]+['P','Y','J','U','V','h']),
                      ('L^3T^-1',F+q[1:]+['Q','R','B']),('L^2',['S'])]:
        for x in names:
            block(C,'D'+str(len(C)),'DECLARE dim='+dim+(' kind=binary' if dim=='1' else ''),x)
    block(C,'N','NONZERO',r'S\ne 0')
    block(C,'Order','ORDER',r'\geq '.join(d[1:]))
    ax('Down',r'U=\frac{R^2}{2S^2}')
    ax('Up',r'V=\frac{(Q-R)^2}{2S^2}')
    ax('Jump','J=U-V+h')
    b('Difference','SUBST from=Jump using=Down,Up',r'J=\frac{R^2}{2S^2}-\frac{(Q-R)^2}{2S^2}+h')
    b('Compact','ALGEBRA from=Difference',r'J=\frac{Q*(2R-Q)}{2S^2}+h')
    P.append('从原式两个相反的速度修正项分别核对上下支路符号。')
    b('LowerSign','ALGEBRA',r'h-\frac{Q*(Q-2R)}{2S^2}=h+\frac{R^2-(Q-R)^2}{2S^2}')
    b('UpperSign','ALGEBRA',r'h+\frac{Q*(2R-Q)}{2S^2}=h+\frac{R^2-(Q-R)^2}{2S^2}')
    b('BottomSign','ALGEBRA',r'h+\frac{B^2-(B-Q)^2}{2S^2}=h+\frac{Q*(2B-Q)}{2S^2}')
    C.append('## 侧孔下支路、上支路与局部连续方程')
    for i in I:
        a,m,z=d[2*i-2:2*i+1]
        ax(f'L{i}',f'{X[i]}+{m}*(1-{z})*J={E[i]}')
        ax(f'T{i}',f'{X[i]}={E[i-1]}+{a}*(1-{m})*J')
        ax(f'C{i}',f'-{F[i-1]}+{F[i]}+{q[i]}={a}*(1-{z})*Q')
    C.append('## 底部与棒端所在段的局部压力关系')
    ax('End',f'{E[n]}+{d[-1]}*J=Y')
    ax('Tail',f'-{F[n]}+B={d[-1]}*Q')
    cases=[f'{E[i]} & {d[2*i]}=0'+(f',{d[2*i-2]}=1' if i>1 else '') for i in I]
    cases.append(f'Y & {d[-1]}=1')
    ax('Rod','P=\\begin{cases}\n'+'\\\\\n'.join(cases)+'\n\\end{cases}')
    b('Total','ADD from='+','.join([f'C{i}' for i in I]+['Tail']),'-'+F[0]+'+B+'+'+'.join(q[1:])+'=Q')
    P.append('下行流量由棒端以下所有出口相加。逐段验证下游累计式，并在棒端所在段检查局部下行流量。')
    total='B+'+'+'.join(f'(1-{d[2*i-1]})*{q[i]}' for i in I)
    ax('FlowName','R='+total)
    b('UpperFlow','ADD from=Total,FlowName',
      'R=Q+'+F[0]+'-'+'-'.join(f'{d[2*i-1]}*{q[i]}' for i in I))
    for i in reversed(list(I)):
        suffix=''.join('+'+q[j] for j in range(i+1,n+1))
        b(f'Flow{i}','ADD from='+','.join([f'C{j}' for j in range(i+1,n+1)]+['Tail']) if i<n else 'ALGEBRA from=Tail',
          f'-{F[i]}+B{suffix}={d[2*i]}*Q')
    P.append('## 接口逐段相消')
    prev='End'
    for i in reversed(list(I)):
        a,m,z=d[2*i-2:2*i+1]
        b(f'Link{i}',f'SUB from=L{i},T{i}',f'{E[i-1]}-{E[i]}+({a}-{z})*J=0')
        b(f'Side{i}',f'ADD from=L{i},{prev}',f'{X[i]}+{m}*J=Y')
        b(f'Port{i-1}',f'ADD from=Link{i},{prev}',f'{E[i-1]}+{a}*J=Y')
        prev=f'Port{i-1}'
    P.append('## 每个棒端位置分别推导底孔方程，随后合并')
    b('Position','SPLIT',','.join(d[1:]))
    for i in I:
        when=f'{d[2*i]}:0'+(f',{d[2*i-2]}:1' if i>1 else '')
        tail='End' if i==n else f'Port{i}'
        b(f'At{i}',f'CASE when={when} via=ADD from=Rod,{tail}','P=Y')
        b(f'Local{i}',f'CASE when={when} via=ADD from=FlowName,Flow{i}',f'R={F[i]}+(1-{d[2*i-1]})*{q[i]}')
    b('AtEnd',f'CASE when={d[-1]}:1 from=Rod','P=Y')
    b('LocalEnd',f'CASE when={d[-1]}:1 from=FlowName','R=B')
    b('Bottom','MERGE over=all from='+','.join([f'At{i}' for i in I]+['AtEnd']),'P=Y')
    P.append('## 直接写出的顶部及第 i 孔式')
    b('Top','SUB from=Port0,Bottom',f'P-J={E[0]}')
    b('TopExpanded','SUBST from=Top using=Jump',f'P-(U-V+h)={E[0]}')
    b('TopCompare','ALGEBRA from=TopExpanded',f'P-U+V={E[0]}+h')
    for i in I:
        b(f'Direct{i}',f'SUB from=Side{i},Bottom',f'P-{d[2*i-1]}*J={X[i]}')
        b(f'Expanded{i}',f'SUBST from=Direct{i} using=Jump',f'P-{d[2*i-1]}*(U-V+h)={X[i]}')
        b(f'Compare{i}',f'ALGEBRA from=Expanded{i}',f'P-U+(1-{d[2*i-1]})*U+{d[2*i-1]}*V={X[i]}+{d[2*i-1]}*h')
    P.append('## 反向检查\n\n将直接解与接口恢复表达式代回局部残差。以下各式不引用任何已知等式。')
    def interface(i):
        return f'(P-{d[2*i]}*J)'
    def flow(i):
        return '(B'+''.join('+'+q[j] for j in range(i+1,n+1))+f'-{d[2*i]}*Q)'
    for i in I:
        a,m,z=d[2*i-2:2*i+1]
        b(f'RecoverL{i}','ALGEBRA',f'(P-{m}*J)+{m}*(1-{z})*J={interface(i)}')
        b(f'RecoverT{i}','ALGEBRA',f'(P-{m}*J)={interface(i-1)}+{a}*(1-{m})*J')
        b(f'RecoverC{i}','ALGEBRA',f'-{flow(i-1)}+{flow(i)}+{q[i]}={a}*(1-{z})*Q')
    b('RecoverEnd','ALGEBRA',f'{interface(n)}+{d[-1]}*J=P')
    b('RecoverTail','ALGEBRA',f'-{flow(n)}+B={d[-1]}*Q')
    rec=[f'{interface(i)} & {d[2*i]}=0'+(f',{d[2*i-2]}=1' if i>1 else '') for i in I]
    rec.append(f'P & {d[-1]}=1')
    b('RecoverRod','ALGEBRA','P=\\begin{cases}\n'+'\\\\\n'.join(rec)+'\n\\end{cases}')
    for name,doc in [('conditions',C),('proof',P)]:
        (root/(name+'.md')).write_text('\n\n'.join(doc)+'\n')

if __name__=='__main__':
    for arg in sys.argv[1:]:generate(int(arg))
