"""验证动态分支作用域与合并的拒绝条件。"""
import unittest
from pathlib import Path
from fcheck import check
from tests.test_fcheck import block

C=block('DECLARE dim=1','x','X')+block('DECLARE dim=1','y','Y')
S=block('SPLIT','x','S')
# 与各分支同一残差的统一公式
A=block('AXIOM',r'y=\sgn(x)','A')
F=''.join(block('CASE when=x:'+str(v)+' from=A','y='+str(v),'F'+str(i)) for i,v in enumerate([-1,0,1]))
G=block('MERGE from=F0,F1,F2 over=all',r'y=\sgn(x)','G')


class Dynamic(unittest.TestCase):
    def ok(self,p,c=C,status='VERIFIED'):
        r=check(c,p)
        self.assertEqual(r['status'],status,r.get('first_error'))
        return r

    def test_reopen(self):
        r=self.ok(S+F+G+block('ALGEBRA from=G',r'y=\sgn(x)','Next'),C+A)
        self.assertEqual([a['remaining'] for a in r['steps'][-2:]],[1,3])

    def test_missing(self):
        self.ok(S+F+G.replace('F0,F1,F2','F0,F2'),C+A,'INVALID_STEP')

    def test_wrong_summary(self):
        self.ok(S+F+G.replace('y=','y=-'),C+A,'INVALID_STEP')

    def test_overlap(self):
        self.ok(S+F+G.replace('F0,F1,F2','F0,F1,F2,A'),C+A,'INVALID_STEP')

    def test_scope(self):
        self.ok(S+F+G+block('ALGEBRA from=F0','y=-1','Next'),C+A,'INVALID_STEP')
        self.ok(S+F+block('ALGEBRA from=F0','y=-1','Next'),C+A,'INVALID_STEP')

    def test_partial(self):
        r=self.ok(block('SPLIT','x,y','Start')+F+G.replace('over=all','over=x'),C+A)
        self.assertEqual((r['peak_branches'],r['branches']),(9,3))

    def test_enum(self):
        c=C+block('DECLARE dim=1 kind=enum size=5','z','Z')
        p=block('SPLIT','z','Start')
        for i in range(5):
            p+=block(f'CASE when=z:{i}',f'z={i}',f'K{i}')
        p+=block('MERGE from=K0,K1,K2,K3,K4','z=z','End')
        r=self.ok(p,c)
        self.assertEqual((r['peak_branches'],r['branches']),(5,1))

    def test_independent(self):
        c=p=''
        for i,x in enumerate('abcdefghijklm'):
            c+=block('DECLARE dim=1',x,'D'+str(i))
            p+=block('SPLIT',x,'S'+str(i))
            p+=block('ALGEBRA',x+'='+x,'A'+str(i))
            p+=block('MERGE from=A'+str(i),x+'='+x,'M'+str(i))
        r=self.ok(p,c)
        self.assertEqual((r['peak_branches'],r['branches']),(3,1))

    def test_side(self):
        root=Path(__file__).resolve().parents[1] / 'examples'/'multi-port'/'ports-3'
        p=(root/'proof.md').read_text()
        c=(root/'conditions.md').read_text()
        r=self.ok(p,c)
        row=next(s for s in r['steps'] if s['label']=='Bottom')
        self.assertEqual((row['checked'],row['remaining']),(7,1))
        self.ok(p.replace('P-d_{3}*J=X_{2}','P+d_{3}*J=X_{2}'),c,'INVALID_STEP')

    def test_enum_direction(self):
        c=C+block('DECLARE dim=1 kind=enum size=4','z','Z')
        self.ok(block('SPLIT','z','Start')+block('CASE when=z:3',r'\sgn(z)=1','Positive'),c)

    def test_nonzero_not_exported(self):
        p=S+block('CASE when=x:1','x/x=1','Div')+block('ALGEBRA','1=1','TrueEq')
        p+=block('MERGE from=TrueEq','1=1','Closed')+block('ALGEBRA','x/x=1','Unsafe')
        self.ok(p,C,'MISSING_CONDITION')
