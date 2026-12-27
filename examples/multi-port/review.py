"""在内存中修改反例，输出本轮核验快照。"""
from pathlib import Path
import sys,json,html
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent.parent))
from fcheck import check
from generate import generate
rows=[]
for n in [1,2,3,6,24]:
    generate(n)
    folder=root/f'ports-{n}'
    c,p=[(folder/f).read_text() for f in ('conditions.md','proof.md')]
    result=check(c,p)
    assert result['status']=='VERIFIED',result.get('first_error')
    steps=[s for s in result['steps'] if s['file']=='推导']
    merge=next(s for s in steps if s['label']=='Bottom')
    assert merge['checked']==2*n+1 and merge['remaining']==1
    rows.append([n,len(steps),merge['checked'],merge['remaining'],result['branches']])
    print(rows[-1])
    if n==3:
        (folder/'report.json').write_text(json.dumps(result,ensure_ascii=False,indent=2))
        bad=[]
        for name,old,new in [('遗漏棒端位于第二段','At1,At2,At3','At1,At3'),
                             ('顶部符号改反','P-J=E_{0}','P+J=E_{0}'),
                             ('中间侧孔损失改反','P-d_{3}*J=X_{2}','P+d_{3}*J=X_{2}'),
                             ('丢掉第二孔流量','+q_{1}+q_{2}+q_{3}=Q','+q_{1}+q_{3}=Q')]:
            assert old in p
            fail=check(c,p.replace(old,new,1))
            assert fail['status']=='INVALID_STEP'
            err=fail['first_error']
            bad.append([name,err['label'],err['branch'],err['reason']])
            print(name,err['label'])
def table(header,values):
    return '<table>'+''.join('<tr>'+''.join('<td>'+html.escape(str(x))+'</td>' for x in line)+'</tr>' for line in [header]+values)+'</table>'
page='''<!doctype html><html lang="zh"><meta charset="utf-8"><title>多孔方程核验</title>
<style>body{font:16px/1.7 sans-serif;color:#143449;max-width:980px;margin:5vh auto;padding:1em}h2{color:#006957}td{padding:10px;border-bottom:1px solid #cdd}tr:first-child{background:#e6f5f1}a{color:#006957}</style>
<h1>多孔方程核验 · fcheck 0.4</h1><p>各口出流、无底部收缩、沿程损失为零，采用相同的损失模型和统一高程。以下为固定孔数的符号结果，未作任意孔数归纳证明。</p>
<h2>五组推导通过</h2>'''
page+=table(['孔数','推导步骤','合并前','合并后','后续重新展开'],rows)
page+='<p>合并得到共同底孔关系 P = Y。继续核验每孔与局部反代时再次使用几何状态，因此最终工况数回升。</p><h2>三孔反例均被拒绝</h2>'
page+=table(['改动','失败位置','首次失败状态','原因'],bad)
page+='<p><a href="notes.md">公式映射</a> · <a href="ports-3/conditions.md">三孔条件</a> · <a href="ports-3/proof.md">三孔推导</a> · <a href="ports-3/report.json">核验明细</a></p></html>'
(root/'report.html').write_text(page)
