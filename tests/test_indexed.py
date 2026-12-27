"""任意长度符号求和、局部二值关系与相邻链核验。"""
from pathlib import Path
import unittest
from fcheck import check
from tests.test_fcheck import block

folder=Path(__file__).resolve().parents[1] / 'examples'/'symbolic-ports'
C=(folder/'conditions.md').read_text()
P=(folder/'proof.md').read_text()


class IndexedTests(unittest.TestCase):
    def verify(self,p=P,c=C,status='VERIFIED',label=None):
        r=check(c,p)
        self.assertEqual(r['status'],status,r.get('first_error'))
        if label:
            self.assertEqual(r['first_error']['label'],label)
        return r

    def test_pipeline(self):
        r=self.verify()
        self.assertEqual(r['parameter'],'k')
        self.assertIn('DirectHole',[s['label'] for s in r['steps']])

    def test_mutations(self):
        for label,old,new in [
            ('Binary','1-d_i','1+d_i'),
            ('Linear','F_{i-1}','F_i'),
            ('All','+q_i','-q_i'),
            ('Telescoped','+F_k','-F_k'),
            ('Closed','d_0 Q','d_k Q'),
            ('Continuity','T+B','T-B'),
            ('Shift','k-1','k'),
            ('First','q_1+',''),
            ('SplitLast','+q_k',''),
            ('EveryPort','E_i+d_i','E_i-d_i'),
            ('DirectHole','m_i J','d_i J'),
            ('After','d_{i-1}-d_i','d_{i-1}+d_i')]:
            with self.subTest(label=label):
                head,tail=P.split('id='+label+' ')
                self.assertIn(old,tail.split('$$')[1])
                self.verify(head+'id='+label+' '+tail.replace(old,new,1),C,'INVALID_STEP',label)

    def test_adjacent_check(self):
        c=C+block('AXIOM range=1..k','E_i=E_i','Wrong')
        r=self.verify(P.replace('from=Link end=End','from=Wrong end=End'),c,'INVALID_STEP','EveryPort')
        self.assertIn('相邻',r['first_error']['reason'])

    def test_without_order(self):
        self.verify(P,C.replace(' kind=descending_binary',''),'INVALID_STEP','Binary')

    def test_bounds(self):
        for s in ['q_0=q_0','q_{k+1}=q_{k+1}',r'\sum_{i=1}^{k}(q_{i-1})=B']:
            self.verify(block('ALGEBRA',s),C,'INVALID_STEP')
        for s in ['q_i=q_i',r'\sum_{i=1}^{k}(q_j)=B',r'\sum_{k=1}^{k}(q_k)=B',
                  r'\sum_{i=2}^{k-1}(q_i)=B',r'\sum_{i=1}^{k}(\sum_{i=1}^{k}(q_i))=B']:
            self.verify(block('ALGEBRA',s),C,'PARSE_ERROR')

    def test_nested_sum_requires_a_valid_equality(self):
        self.verify(block('ALGEBRA',r'\sum_{i=1}^{k}(\sum_{j=1}^{k}(q_j))=B'),C,'INVALID_STEP')

    def test_empty_possible(self):
        self.verify(block('ALGEBRA',r'\sum_{i=2}^{k}(1)=k-1'))
        c=C+block('AXIOM range=2..k','q_i=Q','Restricted')
        self.verify(block('AT from=Restricted at=k','q_k=Q'),c,'INVALID_STEP')

    def test_general(self):
        for s in [r'\sum_{i=1}^{k}(Q)=k Q',
                  r'\sum_{i=1}^{k}((F_i-F_{i-1})/2)=(F_k-F_0)/2',
                  r'\sum_{i=1}^{k}(F_i*F_{i-1})=\sum_{j=0}^{k-1}(F_{j+1}*F_j)',
                  r'\sum_{i=1}^{k}(q_i+B)=\sum_{j=1}^{k}(q_j)+k B']:
            self.verify(block('ALGEBRA',s))

    def test_scope(self):
        self.verify(block('ALGEBRA from=Local','Q=Q'),C,'PARSE_ERROR')
        self.verify(block('ALGEBRA','T=J'),C,'INVALID_STEP')
        self.verify(block('ALGEBRA',r'\sum_{i=1}^{k}(1)=3'),C,'INVALID_STEP')
