"""用演示文档的变体检查错误是否在指定步骤被拒绝。"""
import unittest
from pathlib import Path
from fcheck import check

folder = Path(__file__).resolve().parents[1] / 'examples' / 'basic'
C = (folder/"conditions.md").read_text()
P = (folder/"proof.md").read_text()


def block(rule, expr, label="S"):
    return f"<!-- fcheck: id={label} rule={rule} -->\n$$\n{expr}\n$$\n"


class Cases(unittest.TestCase):
    def verify(self, p=P, c=C, status="VERIFIED", label=None):
        result = check(c,p)
        self.assertEqual(result["status"],status,result.get("first_error"))
        if label:
            self.assertEqual(result["first_error"]["label"],label)

    def test_demo(self):
        self.verify()
        self.assertEqual(check(C,P),check(C,P))

    def test_mutations(self):
        for old,new,label in [
            ("3g(z)","3f(y)","E3"),("3g(z)","2g(z)","E3"),
            ("using=E2","using=E3","E3"),("1+2h+h","1-2h+h","E5"),
            ("{=}1+2h","{=}1+3h","E6"),("=2+2h","=2+h","E7"),
            ("(1+h)^2","u+h","E4")]:
            with self.subTest(new=new):
                self.verify(P.replace(old,new,1),C,"INVALID_STEP",label)

    def test_domain(self):
        self.verify(c=C.replace(r"f(y)\ne",r"y\ne"),status="MISSING_CONDITION",label="E1")
        self.verify(block("ALGEBRA",r"\frac{y}{y}=1"),C,"MISSING_CONDITION")
        self.verify(block("ALGEBRA",r"\frac{1}{3}+\frac{2}{3}=1"))

    def test_dim(self):
        self.verify(c=C.replace("dim=1","dim=L",1),status="INVALID_STEP",label="E1")

    def test_markdown(self):
        self.verify("~~~md\n$$\nbad\n$$\n~~~\n"+P)
        for p in [P+"$$\nx=x\n$$",P+"$$",P+P,"",P+"~~~",P+"$$ x=x $$"]:
            self.verify(p,C,"PARSE_ERROR")

    def test_occurrence(self):
        self.verify(block("SUBST from=E1 using=E2 occurrence=2",r"x=f(y)^2+3g(z)+\frac{1}{f(y)}"))
        self.verify(P+block("SUBST from=E3 using=E2 direction=rl",r"x=f(y)^2+3f(y)+\frac{1}{f(y)}"))

    def test_joint(self):
        c=C+block("AXIOM","y=z","A1")+block("AXIOM","z=h","A2")
        rule="SUBST from=A1 using=A1,A2"
        self.verify(block(rule,"z=h"),c)
        self.verify(block(rule+" mode=sequential","h=h"),c)

    def test_truncate(self):
        self.verify(P+block("ALGEBRA from=E6","u=1+2h"),C,"INVALID_STEP","S")
        self.verify(block("TRUNCATE",r"(1+y)*(1+z)\overset{\operatorname{drop}_{\ge 2}(y,z)}{=}1+y+z"))

    def test_diff(self):
        self.verify(block("DIFF",r"\frac{\mathrm{d}}{\mathrm{d}h}(\sin(h^2))=2h\cos(h^2)"))
        self.verify(block("DIFF",r"\frac{\mathrm{d}}{\mathrm{d}h}(y)=0"),C,"MISSING_CONDITION")

    def test_scope(self):
        self.verify(block("AXIOM","x=1"),C,"PARSE_ERROR")
        self.verify(block("ALGEBRA","x=1"),C,"INVALID_STEP")
        self.verify(block("ALGEBRA",r"\sqrt{x}=x"),C,"PARSE_ERROR")
        self.verify(block("ALGEBRA","x=1","E1"),C,"PARSE_ERROR")
        self.verify(block("ALGEBRA",r"x\overset{O(h)}{=}1"),C,"PARSE_ERROR")

    def test_index(self):
        c=C+block("AXIOM","x=y+z","A")+block("AXIOM","y=h","B_1")+block("AXIOM","z=h","B_2")
        self.verify(block("SUBST from=A using=B_i index=i:1..2","x=h+h"),c)
        self.verify(block("SUBST from=A using=B_i index=i:1..3","x=h+h"),c,"INVALID_STEP")
