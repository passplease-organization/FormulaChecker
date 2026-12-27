"""分界点、跨分支作用域及工程算例回归。"""
import unittest
from pathlib import Path
from fcheck import check
from tests.test_fcheck import block

folder=Path(__file__).resolve().parents[1] / 'examples'/'piecewise'
C=(folder/'conditions.md').read_text()
P=(folder/'proof.md').read_text()
X=block('DECLARE dim=1','x','X')
Z=block('DECLARE dim=1 kind=binary','z','Z')


def piece(rows):
    return block('ALGEBRA',r'1=\begin{cases}'+rows+r'\end{cases}')


class BranchTests(unittest.TestCase):
    def expect(self,c,p,status='VERIFIED',message=''):
        r=check(c,p)
        self.assertEqual(r['status'],status,r.get('first_error'))
        if message:
            self.assertIn(message,r['first_error']['reason'])
        return r

    def test_engineering(self):
        r=self.expect(C,P)
        self.assertEqual(r['branches'],36)
        self.assertEqual(r['steps'][-1]['label'],'Side')

    def test_missing_zero(self):
        r=self.expect(X,piece(r'1&x<0\\1&x>0'),'INVALID_STEP','未覆盖')
        self.assertEqual(r['first_error']['branch'],'x=0')

    def test_overlap(self):
        self.expect(X,piece(r'1&x\le 0\\1&x\ge 0'),'INVALID_STEP','重叠')

    def test_unreachable(self):
        self.expect(X,piece(r'1&x\le 0\\1&x>0\\1&x>0,x<0'),'INVALID_STEP','不可达')

    def test_local_nonzero(self):
        self.expect(X,piece(r'x/x&x\ne 0\\1&x=0'))
        self.expect(X,piece(r'1&x\ne 0\\x/x&x=0'),'MISSING_CONDITION')
        self.expect(X,piece(r'x/x&x\ne 0\\1&x=0')+block('ALGEBRA','x/x=1','Next'),'MISSING_CONDITION')

    def test_independent_magnitude(self):
        self.expect(X,piece(r'x&x>0\\1&x\le 0'),'INVALID_STEP')
        self.expect(C,P.replace('0, & Q_2=0','h_1, & Q_2=0',1),'INVALID_STEP','之差')

    def test_wrong_direction(self):
        self.expect(C,P.replace(r'+\operatorname{sgn}(Q_2)*\begin',r'-\operatorname{sgn}(Q_2)*\begin'),'INVALID_STEP')

    def test_binary(self):
        self.expect(Z,block('ALGEBRA','z^2=z'))
        self.expect(X,block('ALGEBRA','x^2=x'),'INVALID_STEP')
        self.expect(C.replace('rule=ORDER','rule=AXIOM'),P,'PARSE_ERROR')
        self.expect(C[:C.index('<!-- fcheck: id=Order')],P,'INVALID_STEP')

    def test_sign(self):
        self.expect(X,block('ALGEBRA',r'\sgn(-x)=-\operatorname{sgn}(x)'))
        self.expect(X,block('ALGEBRA',r'\sgn(x)^2=1'),'INVALID_STEP')
        self.expect(X,block('ALGEBRA',r'\sgn(x)*x=x^2'),'INVALID_STEP')

    def test_conjunction(self):
        self.expect(X+Z,piece(r'1&x<0,z=0\\1&x\ge 0,z=0\\1&z=1'))
        self.expect(X,piece(r'1&x<1\\1&x\ge 1'),'PARSE_ERROR')

    def test_aligned_add(self):
        c=X+block('AXIOM',r'\begin{aligned} x&=1\\ x+1&=2\end{aligned}','A')
        self.expect(c,block('ADD from=A_1,A_2','2x+1=3'))
        self.expect(c,block('SUB from=A_2,A_1','1=2'),'INVALID_STEP')

    def test_previous(self):
        old=folder.parent/'reverse-flow'
        self.expect((old/'conditions.md').read_text(),(old/'proof.md').read_text())

    def test_explicit_nonzero(self):
        r=self.expect(X+block('NONZERO',r'x\ne 0','N'),piece(r'x/x&x<0\\x/x&x>0'))
        self.assertEqual(r['branches'],2)

    def test_binary_denominator(self):
        self.expect(Z,piece(r'1/(1-z)&z=0\\1/z&z=1'))
        self.expect(Z,piece(r'1/z&z=0\\1/z&z=1'),'MISSING_CONDITION')

    def test_condition_location(self):
        r=self.expect(X,piece('1&x>y'),'PARSE_ERROR')
        self.assertEqual(r['first_error']['label'],'S')
