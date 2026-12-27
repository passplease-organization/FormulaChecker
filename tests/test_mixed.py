"""动态工况与符号方程族的联合回归。"""
from pathlib import Path
import unittest
from fcheck import check
from tests.test_fcheck import block

root=Path(__file__).resolve().parents[1] / 'examples'/'mixed'
C,P=[(root/file).read_text() for file in ('conditions.md','proof.md')]
BASE=C.split('<!-- fcheck: id=Path')[0]

class Mixed(unittest.TestCase):
    def verify(self,p=P,c=C,status='VERIFIED',label=None):
        r=check(c,p)
        self.assertEqual(r['status'],status,r.get('first_error'))
        if label:
            self.assertEqual(r['first_error']['label'],label)
        return r

    def test_product(self):
        r=self.verify()
        self.assertEqual(r['parameter'],'k')
        values={s['label']:(s.get('checked'),s.get('remaining')) for s in r['steps']}
        self.assertEqual([values[x] for x in ['Local','All','Reopen']],[(9,3),(3,1),(3,3)])

    def test_faults(self):
        for label,old,new in [
            ('Local','Back,Still,Forward','Back,Forward'),
            ('Local',r'\sgn(q_i)',r'\sgn(Q)'),
            ('Zero','E_0-E_k','E_0+E_k'),
            ('All','Neg,Zero,Pos','Neg,Pos'),
            ('Reopen',r'\sgn(q_j)',r'\sgn(q_k)'),
            ('Reopen','+\\sgn(q_k)*h_k','')]:
            with self.subTest(label=label,old=old):
                left,right=P.split('id='+label+' ')
                self.verify(left+'id='+label+' '+right.replace(old,new,1),C,'INVALID_STEP',label)

    def test_unmerged(self):
        self.verify(block('SUM from=Path','E_0-E_k=0'),C,'PARSE_ERROR')
        self.verify(P+block('ALGEBRA range=1..k from=Back','E_i=E_i'),C,'INVALID_STEP')

    def test_raw_local_sign_not_global(self):
        self.verify(block('ALGEBRA',r'\sum_{i=1}^{k}(\sgn(q_i)*h_i)=\sgn(q_k)*\sum_{i=1}^{k}(h_i)'),BASE,'INVALID_STEP')
        self.verify(block('ALGEBRA range=1..k',r'\sgn(-q_i)=-\sgn(q_i)'),BASE)

    def test_local_zero(self):
        start=block('SPLIT','q_i','Start')
        self.verify(start+block('CASE when=q_i:0 range=1..k','q_i=0'),BASE)
        self.verify(start+block('CASE when=q_i:1 range=1..k','q_i=0'),BASE,'INVALID_STEP')
        self.verify(start+block('CASE when=q_i:0 range=0..k','Q=Q'),BASE,'PARSE_ERROR')

    def test_guard_is_not_parameter(self):
        self.verify(block('SPLIT','k'),BASE,'PARSE_ERROR')
        self.verify(block('SPLIT','q_k'),BASE,'PARSE_ERROR')

    def test_case_chain(self):
        c=BASE+block('AXIOM range=1..k','E_{i-1}=E_i','Link')+block('AXIOM','E_k=0','End')
        self.verify(block('SPLIT','Q','Start')+block('CASE via=CHAIN when=Q:1 from=Link end=End range=1..k','E_i=0'),c)

    def test_scalar_domains(self):
        c=BASE+block('DECLARE dim=1 kind=binary','x','X')+block('DECLARE dim=1 kind=enum size=3','z','Z')
        r=self.verify(block('SPLIT','z,x','Start')+block('ALGEBRA range=1..k','x^2*q_i=x*q_i'),c)
        self.assertEqual(r['branches'],6)

    def test_flag(self):
        c=BASE+block('ARRAY start=0 dim=1 kind=descending_binary','d','Flag')
        r=self.verify(block('ALGEBRA range=1..k',r'd_i=\begin{cases}0&d_i=0\\1&d_i=1\end{cases}'),c)
        self.assertEqual(r['branches'],2)

    def test_scalar_nonzero(self):
        c=BASE+block('NONZERO',r'Q\ne 0','NZ')
        r=self.verify(block('ALGEBRA range=1..k',r'\sgn(Q)^2*q_i=q_i'),c)
        self.assertEqual(r['branches'],2)

    def test_previous_k_proof_with_direction(self):
        folder=root.parent/'symbolic-ports'
        c,p=[(folder/file).read_text() for file in ('conditions.md','proof.md')]
        p+=block('SPLIT','B','BottomSplit')
        for v,name in [(-1,'Back'),(0,'Stopped'),(1,'Forward')]:
            p+=block(f'CASE when=B:{v} via=SUM from=Linear',
                     r'-F_0+F_k+\sum_{i=1}^{k}(q_i)=(d_0-d_k)*Q',name)
        p+=block('MERGE from=Back,Stopped,Forward over=all',
                 r'-F_0+F_k+\sum_{i=1}^{k}(q_i)=(d_0-d_k)*Q','FlowSummary')
        self.assertEqual(self.verify(p,c)['branches'],1)
