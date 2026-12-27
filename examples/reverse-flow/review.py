from pathlib import Path
import subprocess,sys,json,html
from collections import Counter
from generate import block,save
p=Path('proof.md').read_text()
save('reference-velocity',['# 在上行收缩工况下，两种损失表达式是否恒等？','左侧采用原文底部写法，右侧按统一小截面速度规则代入。两侧均为单位质量能量。',block('Speed','ALGEBRA',r'\frac{A}{2S}*\frac{Q_1^2}{2S^2}=\frac{1}{2}*(1-\frac{S-A}{S})*\frac{Q_1^2}{2(S-A)^2}')])
rows=['# 倒流推导实测报告','使用未修改的 fcheck 0.2.0，运行目录为本目录。','~~~sh','python3 ../../fcheck.py check proof.md','python3 review.py','~~~','## 命令行实测']
def run(name,file,code,label=None):
    proc=subprocess.run([sys.executable,'../../fcheck.py','check',file,'--json'],capture_output=True,text=True)
    r=json.loads(proc.stdout)
    e=r.get('first_error',{})
    print(name,proc.returncode,r['status'],e.get('label'))
    assert proc.returncode==code and e.get('label')==label
    rows.append(f"- {name}（{file}）退出码 {code}，{r['status']} "+str(e.get('label',''))+' '+e.get('reason',''))
    return r
r=run('转写推导','proof.md',0)
Path('report.json').write_text(json.dumps(r,ensure_ascii=False,indent=2))
run('直接保留符号函数','original-expression.md',2,'Raw')
run('两种参考速度的恒等性','reference-velocity.md',1,'Speed')
for label,old,new in [('B3','Q_2^2-Q_1^2','Q_1^2-Q_2^2'),('S100','Q_1-1','Q_1+1'),('R10','-s_1 u+s_2 v','s_1 u+s_2 v'),('V1','=-2','=2'),('T6','+g L','-g L')]:
    head,tail=p.split('id='+label+' ')
    assert old in tail.split('$$')[1]
    file='counterexample-'+label.lower()+'.md'
    Path(file).write_text(head+'id='+label+' '+tail.replace(old,new,1))
    run(f'故意将 {old} 改为 {new}',file,1,label)
steps=[s for s in r['steps'] if s['file']=='推导']
rows+=['## 覆盖范围',f"共 {len(steps)} 步，"+'，'.join(f'{k} {v} 步' for k,v in Counter(s['rule'] for s in steps).items())+'。','仅核验转写后的恒等式和代入。符号函数取值、几何分支和三通路径由人工选定。输入的能量关系与经验损失系数没有被证明。未覆盖零流量切换、全部三通工况或求解器收敛性。','## 通过的步骤']
rows.extend(f"{s['label']} 第{s['line']}行 {s['rule']}\n\n~~~latex\n{s['formula']}\n~~~" for s in steps)
save('historical-report',rows)
Path('report.html').write_text('<!doctype html><meta charset="utf-8"><title>倒流推导实测</title><style>body{max-width:920px;margin:3em auto;padding:1em;color:#173452}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:16px/1.7 monospace}</style><pre>'+html.escape('\n\n'.join(rows))+'</pre>')
