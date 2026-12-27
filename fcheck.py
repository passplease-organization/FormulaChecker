"""受限 Markdown 工程公式核验器。仅使用标准库。"""
if __name__ == "__main__":
    import sys
    sys.modules["fcheck"] = sys.modules[__name__]
import argparse
import json
import re
import sys
from pathlib import Path

ZERO = (0, 0, 0, 0)
BASE = "MLTΘ"
FUN = {r"\sin", r"\cos", r"\exp"}
NAME = r"(?:[a-zA-Z]|\\[a-zA-Z]+)(?:_(?:\{[a-zA-Z0-9]+\}|[a-zA-Z0-9]))?"
TOKEN = re.compile(NAME + r"|[0-9]+|[()+*/^{}-]")
ONE = ("n", 1)
NIL = ("n", 0)


class Error(Exception):
    def __init__(self, reason, status="INVALID_STEP"):
        self.status = status
        super().__init__(reason)


def require(ok, reason, status="INVALID_STEP"):
    if not ok:
        raise Error(reason, status)


def syntax(ok, reason):
    require(ok, reason, "PARSE_ERROR")


def blocks(source):
    fence = pending = body = None
    for line, raw in enumerate(source.splitlines(), 1):
        s = raw.strip()
        if body is not None:
            if s == "$$":
                syntax(body, "空公式")
                yield start, pending, " ".join(body)
                pending = body = None
            else:
                syntax("$$" not in s, "公式分隔符必须独立成行")
                body.append(s)
            continue
        if fence:
            if re.fullmatch(fence[0] + "{%d,}" % len(fence), s):
                fence = None
            continue
        m = re.match(r"(^\x60{3,}|^~{3,})", s)
        if m:
            syntax(not pending, "指令后应紧跟公式")
            fence = m[1]
        elif s == "$$":
            syntax(pending, f"第 {line} 行大公式没有核验指令")
            body, start = [], line
        elif s.startswith("<!-- fcheck:"):
            syntax(not pending and s.endswith("-->"), f"第 {line} 行指令格式错误")
            pending = {}
            for field in s[12:-3].split():
                key, sep, value = field.partition("=")
                syntax(sep and value and key not in pending, "指令参数重复或缺值")
                pending[key] = value
            syntax(pending, "空指令")
        else:
            syntax("$$" not in s and "fcheck:" not in s, f"第 {line} 行指令或公式未独立成行")
            syntax(not pending or not s, "指令后应紧跟公式")
    syntax(fence is None and body is None and pending is None, "存在未闭合代码块、公式或悬空指令")


def clean(s):
    return re.sub(r"_\{([a-zA-Z0-9]+)\}", r"_\1", s)


class Parser:
    def __init__(self, source, symbols):
        self.symbols = symbols
        self.tokens = []
        source = re.sub(r"\\(?:left(?=\()|right(?=\))|,)", " ", source)
        source = re.sub(r"\\(?:cdot|times)\b", "*", source)
        for part in source.split():
            ts = TOKEN.findall(part)
            syntax(not re.search(r"_[a-zA-Z0-9][0-9]",part) and "".join(ts) == part, "无法解析 " + part)
            self.tokens.extend(map(clean, ts))
        self.tokens.reverse()

    def peek(self):
        return self.tokens[-1] if self.tokens else ""

    def take(self, expected=None):
        syntax(self.tokens and (not expected or expected == self.peek()),
               "期待 " + (expected or "表达式") + "，遇到 " + (self.peek() or "末尾"))
        return self.tokens.pop()

    def group(self, left, right):
        self.take(left)
        a = self.expr()
        self.take(right)
        return a

    def expr(self, minimum=0):
        t = self.take()
        if t in ("+", "-"):
            a = self.expr(3)
            if t == "-":
                a = ("*", ("n", -1), a)
        elif t.isdigit():
            a = ("n", int(t))
        elif t in ("(", "{"):
            a = self.expr()
            self.take(")" if t == "(" else "}")
        elif t == r"\frac":
            a = ("/", self.group("{", "}"), self.group("{", "}"))
        elif t in FUN or (t in self.symbols and self.symbols[t][1] == "func"):
            a = ("f", t, self.group("(", ")"))
        else:
            syntax(t in self.symbols, "未声明的符号或不支持的命令 " + t)
            syntax(self.peek() != "(", t + " 后接括号有歧义，乘法请写 *")
            a = ("v", t)
        while self.peek() and self.peek() not in (")", "}"):
            op = self.peek()
            prec = {"+": 1, "-": 1, "^": 4}.get(op, 2)
            if prec < minimum:
                break
            if op == "^":
                self.take()
                braces = self.peek() == "{"
                if braces:
                    self.take()
                power = self.take()
                syntax(power.isdigit() and (braces or len(power)==1) and int(power) <= 32, "仅支持 0 到 32 的整数幂")
                if braces:
                    self.take("}")
                syntax(self.peek() != "^", "连续幂必须加括号")
                a = ("^", a, int(power))
            else:
                if op in ("+", "-", "*", "/"):
                    self.take()
                else:
                    syntax(not op.isdigit(), "数字前请写乘号")
                    op = "*"
                a = (op, a, self.expr(prec + 1))
        return a

    def parse(self):
        a = self.expr()
        syntax(not self.tokens, "多余的括号")
        return a


def literal_zero(a):
    # 仅无单位的字面零及纯数字乘积可按上下文赋予量纲。
    return a==NIL or (a[0]=="*" and
        all(t[0] in ("n","*") for t in walk(a)) and any(t==NIL for t in walk(a)))


def children(a):
    return [x for x in a[1:] if isinstance(x, tuple)]


def walk(a):
    yield a
    for x in children(a):
        yield from walk(x)


def replace(a, pairs, counts, occurrence):
    if a in pairs:
        counts[a] += 1
        if occurrence == "all" or counts[a] == int(occurrence):
            return pairs[a]
    return (a[0], *(replace(x, pairs, counts, occurrence) if isinstance(x, tuple)
                     else x for x in a[1:]))


# 稀疏多项式。键为排序后的因子元组，系数使用精确整数。
UNIT = {(): 1}


def add(p, q, sign=1):
    r = p.copy()
    for k, v in q.items():
        r[k] = r.get(k, 0) + sign*v
        if not r[k]:
            del r[k]
    return r


def mul(p, q):
    require(len(p)*len(q) <= 50000, "多项式展开过大", "RESOURCE_LIMIT")
    r = {}
    for a, x in p.items():
        for b, y in q.items():
            require(len(a)+len(b) <= 256, "多项式次数过高", "RESOURCE_LIMIT")
            k = tuple(sorted(a+b))
            r[k] = r.get(k, 0) + x*y
            require(r[k].numerator.bit_length() <= 16384, "系数过大", "RESOURCE_LIMIT")
    return {k:v for k,v in r.items() if v}


def rational(a):
    op = a[0]
    if op == "n":
        return ({(): a[1]} if a[1] else {}), UNIT
    if op in ("v", "f"):
        return {(a,): 1}, UNIT
    p, q = rational(a[1])
    if op == "^":
        x = y = UNIT
        for _ in range(a[2]):
            x, y = mul(x,p), mul(y,q)
        return x, y
    x, y = rational(a[2])
    if op in ("+", "-"):
        return add(mul(p,y), mul(q,x), 1 if op == "+" else -1), mul(q,y)
    return (mul(p,x), mul(q,y)) if op == "*" else (mul(p,y), mul(q,x))


def same(a, b):
    return not rational(("-", a, b))[0]


def diff(a, var, symbols):
    op, x = a[:2]
    if op == "n":
        return NIL
    if op == "v":
        if a == var:
            return ONE
        require(symbols[x][1] in ("const", "independent"), x+" 对求导变量的依赖未知", "MISSING_CONDITION")
        return NIL
    if op == "f":
        require(x in FUN, "未支持自定义函数的导数", "UNSUPPORTED")
        outer = {r"\sin": ("f", r"\cos", a[2]), r"\cos": ("*", ("n",-1), ("f",r"\sin",a[2])),
                 r"\exp": a}[x]
        return ("*", outer, diff(a[2],var,symbols))
    y = a[2]
    dx = diff(x,var,symbols)
    if op == "^":
        return ("*", ("*", ("n", y), ("^", x, y-1)), dx) if y else NIL
    dy = diff(y,var,symbols)
    if op in ("+", "-"):
        return (op, dx, dy)
    if op == "*":
        return ("+", ("*",dx,y), ("*",x,dy))
    return ("/", ("-", ("*",dx,y), ("*",x,dy)), ("^", y, 2))


def dimension(s):
    if s == "1":
        return ZERO
    parts = re.findall(r"([MLTΘ])(?:\^(-?\d+))?", s)
    syntax("".join(k+("^"+v if v else "") for k,v in parts) == s, "量纲格式错误")
    return tuple(sum(int(v or 1) for k,v in parts if k == unit) for unit in BASE)


def combine(x, y, sign=1):
    return tuple(a+sign*b for a,b in zip(x,y))


# 有限分支：连续量只区分符号，绝不把非零连续量替换为 ±1。
SIGN = re.compile(r"\\(?:operatorname\{sgn\}|sgn)\s*\(\s*(-?)\s*("+NAME+r")\s*\)")
GUARD = re.compile(r"("+NAME+r")\s*(>=|<=|>|<|=|\\geq?|\\leq?|\\neq?)\s*([01])")
CASES = re.compile(r"\\begin\{cases\}(.*?)\\end\{cases\}")
BREAK = r"\\\\(?:\[\d+pt\])?"


def guards(s):
    result = []
    for part in re.split(r",|\\land\b", s):
        m = GUARD.fullmatch(part.strip())
        syntax(m, "分支须用单个变量与零比较，二值量可与一比较。不支持 "+part)
        op = {r"\ge":">=",r"\geq":">=",r"\le":"<=",r"\leq":"<=",
              r"\ne":"!=",r"\neq":"!="}.get(m[2], m[2])
        result.append((clean(m[1]),op,int(m[3])))
    return result


def branches(body):
    for line in re.split(BREAK,body):
        pair = line.split("&")
        syntax(len(pair)==2, "cases 每行需要表达式和条件")
        value = pair[0].strip().removesuffix(",").strip()
        syntax(value, "分支值为空")
        yield value, guards(pair[1])


def aligned(meta, s):
    m = re.fullmatch(r"\\begin\{aligned\}(.*)\\end\{aligned\}",s)
    if not m:
        yield meta,s
        return
    syntax(r"\begin{cases}" not in s and meta.get("id"), "aligned 不能嵌套 cases 或缺少标签")
    for i,line in enumerate(re.split(BREAK,m[1]),1):
        syntax(line.count("&")<=1 and ("&" not in line or "&=" in line), "请用 &= 对齐每行的等号")
        yield dict(meta,id=meta["id"]+"_"+str(i)),line.replace("&=","=").strip()


def order_names(s):
    seq = [clean(t.strip()) for t in re.split(r"\\geq?|>=",s)]
    syntax(len(seq)>1 and len(set(seq))==len(seq),"ORDER 需要不同二值变量组成的降序链")
    return seq


def describe(w,binary):
    return "，".join(x+("="+str(v) if x in binary else {-1:"<0",0:"=0",1:">0"}[v])
                     for x,v in w.items())


def point_axis(kernel,x):
    return x.endswith("_i") and x[:-2] in getattr(kernel,"arrays",{})


def select(s,kernel,used):
    def variable(x):
        if point_axis(kernel,x):
            return kernel.state[x]
        syntax(x in kernel.symbols and kernel.symbols[x][1] in ("var","const","independent","binary","enum"),
               "分支变量必须是已声明的基础量 "+x)
        return kernel.state[x]

    def sign(m):
        if hasattr(kernel,"arrays") and "_" in m[2]:
            return m[0]
        v = variable(clean(m[2]))
        v = (v > 0) - (v < 0)
        return "("+str(-v if m[1] else v)+")"

    def choose(m):
        matches = []
        for i,(value,terms) in enumerate(branches(m[1]),1):
            ok = True
            for x,op,b in terms:
                v = variable(x)
                syntax(not b or x in kernel.binary, "连续量仅支持与零比较")
                ok &= {"=":v==b,"!=":v!=b,"<":v<b,">":v>b,"<=":v<=b,">=":v>=b}[op]
            if ok:
                matches.append((i,value))
        require(matches,"分段未覆盖当前工况")
        require(len(matches)==1,"分段重叠，命中行 "+str([i for i,_ in matches]))
        i,value = matches[0]
        used.add(i)
        return "("+value+")"

    syntax(len(CASES.findall(s))<=1,"每条等式最多一个 cases")
    return SIGN.sub(sign,CASES.sub(choose,s))


def specialize(a,state,binary):
    if a[0]=="v" and a[1] in state and (a[1] in binary or state[a[1]]==0):
        return ("n",state[a[1]])
    return tuple(specialize(t,state,binary) if isinstance(t,tuple) else t for t in a)


class Kernel:
    def __init__(self,state,binary):
        self.state,self.binary=state,binary
        self.symbols = {}
        self.nonzero = set()
        self.eqs = {}
        self.ids = set()
        self.defined = set()

    def parse(self, s):
        return Parser(s, self.symbols).parse()

    def nz(self, a):
        if a[0]=="v" and a[1] in self.state:
            return self.state[a[1]]!=0
        if self.binary and a[0] in ("+","-"):
            # 二值代入后若只剩非零常数，可直接证明该支分母非零。
            value=specialize(a,self.state,self.binary)
            if all(t[0] in ("n","+","-","*","^") for t in walk(value)):
                return not same(value,NIL)
        if a in self.nonzero:
            return True
        if a[0] == "n":
            return a[1] != 0
        if a[0] in ("*", "/"):
            return self.nz(a[1]) and self.nz(a[2])
        if a[0] == "^":
            return self.nz(a[1])
        return a[0] == "f" and a[1] == r"\exp"

    def dim(self, a, fresh=None):
        op, x = a[:2]
        if op == "n":
            return ZERO
        if op == "v":
            d, kind, _ = self.symbols[x]
            require(kind != "derived" or x in self.defined or x == fresh, x+" 尚未定义")
            return d
        if op == "f":
            d, _, arg = self.symbols.get(x, (ZERO, None, ZERO))
            require(self.dim(a[2]) == arg, "函数 "+x+" 的参数量纲错误")
            return d
        d = self.dim(x)
        y = a[2]
        if op == "^":
            if not y:
                require(self.nz(x), "零次幂需要非零底数", "MISSING_CONDITION")
            return tuple(v*y for v in d)
        e = self.dim(y)
        if op in ("+", "-"):
            require(d == e or literal_zero(x) or literal_zero(y), "加减项量纲不一致")
            return e if literal_zero(x) else d
        if op == "/":
            require(self.nz(y), "缺少非零条件，分母为 "+str(y), "MISSING_CONDITION")
        return combine(d,e,1 if op == "*" else -1)

    def get(self, label):
        require(label in self.eqs, "无法引用 "+label+"，仅允许先前的精确等式")
        return self.eqs[label]

    def step(self, meta, s, base):
        label, rule = meta.get("id",""), meta.get("rule","")
        syntax(re.fullmatch(r"[A-Za-z]\w*", label) and label not in self.ids, "标签无效或重复")
        self.ids.add(label)
        keys = {"ORDER":"", "ADD":"from","SUB":"from","DECLARE":"dim kind arg", "NONZERO":"", "AXIOM":"", "DEFINE":"",
                "SUBST":"from using direction occurrence mode index", "ALGEBRA":"from",
                "TRUNCATE":"from", "DIFF":""}
        require(rule in keys, "未支持规则 "+rule, "UNSUPPORTED")
        syntax(set(meta) <= {"rule","id",*keys[rule].split()}, "未知指令参数")
        syntax(base == (rule in ("DECLARE","NONZERO","AXIOM","ORDER")), "全局条件只能写在条件文件，推导只能写在推导文件")
        if rule=="ORDER":
            syntax(all(x in self.symbols and x in self.binary for x in order_names(s)),"请先声明二值量")
            return
        if rule == "DECLARE":
            name, kind = clean(s), meta.get("kind","var")
            syntax(re.fullmatch(NAME,s) and re.fullmatch(
                r"(?:[a-zA-Z]|\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|theta|rho|mu|nu|xi|eta|lambda|sigma|omega|phi|tau|Delta|Omega|Phi|pi))(?:_[a-zA-Z0-9]+)?",name)
                   and name not in self.symbols and name not in FUN
                   and name not in (r"\frac", r"\left", r"\right", r"\cdot", r"\times"),
                   "符号重复或无效 "+s)
            syntax(kind in ("var","func","independent","const","derived","binary") and "dim" in meta
                   and ("arg" in meta) == (kind == "func"), "声明需要量纲，函数还需要参数量纲")
            syntax(kind!="binary" or meta["dim"]=="1","二值量必须无量纲")
            self.symbols[name] = dimension(meta["dim"]), kind, dimension(meta.get("arg","1"))
            return
        if rule == "NONZERO":
            parts = re.split(r"\\ne(?:q)?\s*0\s*$", s)
            syntax(len(parts)==2, r"应写为表达式 \ne 0")
            a = self.parse(parts[0])
            self.dim(a)
            require(not same(a,NIL), "恒为零的表达式不能声明非零")
            self.nonzero.add(a)
            return
        if rule == "DIFF":
            m = re.fullmatch(r"\\frac\{\\mathrm\{d\}\}\{\\mathrm\{d\}([a-zA-Z])\}\s*\((.+)\)\s*=(.+)",s)
            syntax(m, r"要求 \frac{\mathrm{d}}{\mathrm{d}x}(表达式)=导数")
            v,a,b = map(self.parse,m.groups())
            syntax(self.symbols[v[1]][1]=="independent", "求导变量须声明为独立变量")
            require(combine(self.dim(a), self.dim(v), -1)==self.dim(b) or b==NIL, "导数量纲错误")
            require(same(diff(a,v,self.symbols),b), "导数不一致")
            return
        if rule == "TRUNCATE":
            m = re.fullmatch(r"(.+?)\\overset\{\\operatorname\{drop\}_\{\\ge\s*(\d+)\}\(([^)]+)\)\}\{=\}(.+)",s)
            syntax(m, r"截断等号格式为 \overset{\operatorname{drop}_{\ge 2}(h)}{=}")
            left,right = m[1],m[4]
        else:
            sep = r"\overset{\mathrm{def}}{=}" if rule == "DEFINE" else "="
            syntax(s.count(sep)==1, "需要唯一的对应等号")
            left,right = s.split(sep)
        a,b = self.parse(left), self.parse(right)
        fresh = None
        if rule == "DEFINE":
            fresh = a[1]
            require(a[0]=="v" and self.symbols[fresh][1]=="derived" and fresh not in self.defined,
                    "定义左侧必须是尚未定义的 derived 符号")
        da,db = self.dim(a,fresh),self.dim(b)
        require(da==db or literal_zero(a) or literal_zero(b), "等号两侧量纲不一致")
        if fresh:
            self.defined.add(fresh)
        if rule in ("ALGEBRA","ADD","SUB"):
            def equal(x,y):
                return same(specialize(x,self.state,self.binary),specialize(y,self.state,self.binary))
            if rule in ("ADD","SUB"):
                refs = meta.get("from","").split(",")
                syntax(len(refs)>=2,"方程加减至少需要两个依据")
                p,q = self.get(refs[0])
                for ref in refs[1:]:
                    x,y=self.get(ref)
                    op="+" if rule=="ADD" else "-"
                    p,q=(op,p,x),(op,q,y)
                    self.dim(p)
                    self.dim(q)
            else:
                p,q = self.get(meta["from"]) if "from" in meta else (NIL,NIL)
            residual = ("-",a,b)
            require(equal(residual,("-",p,q)) or equal(residual,("-",q,p)), "等式两侧之差与依据不一致")
        elif rule == "SUBST":
            syntax("from" in meta and "using" in meta, "替换需要 from 和 using")
            original = self.get(meta["from"])
            direction = meta.get("direction","lr")
            occ = meta.get("occurrence","all")
            mode = meta.get("mode","simultaneous")
            syntax(direction in ("lr","rl") and mode in ("simultaneous","sequential")
                   and (occ=="all" or re.fullmatch("[1-9][0-9]*",occ)), "替换参数错误")
            labels = meta["using"].split(",")
            if "index" in meta:
                span = re.fullmatch(r"([a-zA-Z]):(\d+)\.\.(\d+)",meta["index"])
                syntax(span and len(labels)==1 and labels[0].endswith("_"+span[1]),
                       "有限批量替换要求 using=A_i index=i:1..3")
                first,last = int(span[2]),int(span[3])
                syntax(0 <= last-first < 1000, "指标区间无效或超过一千项")
                labels = [labels[0][:-1]+str(i) for i in range(first,last+1)]
            pairs = [self.get(k)[::1 if direction=="lr" else -1] for k in labels]
            syntax(occ=="all" or len(pairs)==1, "指定位置仅适用于单条依据")
            for group in ([pairs] if mode=="simultaneous" else [[p] for p in pairs]):
                table = dict(group)
                require(len(table)==len(group) and all(t not in table for u in table for t in list(walk(u))[1:]),
                        "同时替换的模式重复或嵌套")
                counts = dict.fromkeys(table,0)
                original = tuple(replace(x,table,counts,occ) for x in original)
                require(all(n >= (1 if occ=="all" else int(occ)) for n in counts.values()), "未找到指定的替换结构或位置")
                for x in original:
                    self.dim(x)
            require(original==(a,b), "替换结果不匹配，请检查遗漏、方向或额外化简")
        elif rule == "TRUNCATE":
            order = int(m[2])
            vs = [self.parse(x) for x in m[3].split(",")]
            syntax(order>0 and len(set(vs))==len(vs) and all(x[0]=="v" for x in vs), "截断变量或阶数错误")
            if "from" in meta:
                p,q = self.get(meta["from"])
                require(p==a, "截断前后左侧必须相同")
            else:
                q = a
            for x in (q,b):
                require(all(t[0] in ("v","n","+","-","*","^") for t in walk(x)),
                        "形式截断仅支持多项式", "UNSUPPORTED")
            def low(poly):
                return {k:v for k,v in poly.items() if sum(t in vs for t in k)<order}
            before, after = rational(q)[0], rational(b)[0]
            require(low(before)==after, "低阶系数错误或仍保留待截断项")
            return
        self.eqs[label] = a,b
        # 只在已验证精确等式的两个整侧之间传递非零性。
        if self.nz(a) or self.nz(b):
            self.nonzero.update((a,b))


def axes(s, symbols):
    names={clean(t[2]) for t in SIGN.finditer(s)}
    for case in CASES.finditer(s):
        for _,terms in branches(case[1]):
            names.update(x for x,_,_ in terms)
    # 只在表达式实际使用离散量时展开。
    for token in TOKEN.findall(s):
        x=clean(token)
        if x in symbols and symbols[x][1] in ("binary","enum"):
            names.add(x)
    return names


def situations(active, domains, orders, nz):
    states=[{}]
    for x in sorted(active):
        options=domains.get(x,(-1,0,1))
        out=[]
        for w in states:
            for v in options:
                if v==0 and x in nz:
                    continue
                trial={**w,x:v}
                if all(a not in trial or b not in trial or trial[a]>=trial[b] for a,b in orders):
                    out.append(trial)
        require(0<len(out)<=4096,"工况为空或超过 4096","RESOURCE_LIMIT")
        states=out
    return states


def when(text,active,domains):
    tests={}
    for item in text.split(","):
        x,_,v=item.partition(":")
        x=clean(x)
        syntax(x in active and x not in tests and re.fullmatch("-?[0-9]+",v),
               "when 需要已展开的变量和状态编号，例如 Q:1")
        tests[x]=int(v)
        syntax(tests[x] in domains.get(x,(-1,0,1)),"状态编号越界")
    return tests


def key(state,scope):
    return tuple(state[x] for x in scope)


def dynamic(rows,result,row,indexed=False):
    # 每条全局结论保存自己的分支表。合并后不携带任何单一分支的假设。
    if indexed:
        from indexed import Indexed
        common=Indexed()
        result.update(parameter="k",domain="任意正整数")
    else:
        common=Kernel({},set())
    domains,orders,nz={},set(),set()
    active,ids=set(),set()
    facts={}
    # 只缓存上一组有效工况，合并后立即释放旧的组合表。
    previous=None
    def enumerate_active():
        nonlocal previous
        if previous is None or previous[0]!=active:
            previous=(active.copy(),situations(active,domains,orders,nz))
        return previous[1]
    result["peak_branches"]=1
    for base,line,meta,s in rows:
        label,rule=meta.get("id",""),meta.get("rule","")
        row.clear()
        row.update(file="条件" if base else "推导",line=line,label=label,rule=rule,formula=s)
        syntax(re.fullmatch(r"[A-Za-z]\w*",label) and label not in ids,"标签无效或重复")
        ids.add(label)
        if indexed and "range" in meta:
            row["range"]=meta["range"]
        if indexed and rule in ("PARAM","ARRAY"):
            common.step_index(meta,s,base)
            if rule=="ARRAY" and s in common.descending:
                domains[s+"_i"]=(0,1)
                previous=None
            result["steps"].append(row.copy())
            continue
        if rule in ("DECLARE","ORDER","NONZERO"):
            if indexed and rule=="DECLARE":
                syntax(re.fullmatch("[a-zA-Z]",s) and s!="i" and s not in common.arrays
                       and meta.get("kind","var") in ("var","const","independent","binary","enum"),
                       "符号模式标量须为单字母，且不能与指标或序列重名")
            if indexed and rule=="NONZERO":
                syntax(re.fullmatch(r"[A-Za-z]\s*\\neq?\s*0",s),"符号模式仅支持单一标量非零条件")
            previous=None
            if rule=="DECLARE" and meta.get("kind")=="enum":
                size=meta.get("size","")
                syntax(size.isdigit() and 2<=int(size)<=4096 and meta.get("dim")=="1","工况编号需指定 size=2 至 4096 且无量纲")
                meta=meta.copy()
                meta.pop("size")
                meta["kind"]="binary"
                common.step(meta,s,base)
                common.symbols[clean(s)]=(ZERO,"enum",ZERO)
                domains[clean(s)]=range(int(size))
            else:
                common.step(meta,s,base)
                if rule=="DECLARE" and meta.get("kind")=="binary":
                    domains[clean(s)]=(0,1)
                    common.binary.add(clean(s))
                if rule=="ORDER":
                    seq=order_names(s)
                    orders.update(zip(seq,seq[1:]))
                    # 部分合并隐藏中间量后，仍保留传递的顺序约束。
                    for x in sorted(common.binary):
                        orders.update([(a,b) for a,c in orders if c==x for d,b in orders if d==x])
                if rule=="NONZERO":
                    m=re.fullmatch("("+NAME+r")\s*\\neq?\s*0",s)
                    if m:
                        nz.add(clean(m[1]))
            result["steps"].append(row.copy())
            continue
        syntax(not base or rule=="AXIOM","条件文件中只能声明前提")
        own=axes(SIGN.sub(lambda m:"" if "_" in m[2] else m[0],s) if indexed else s,common.symbols)
        extra=("SUM","AT","CHAIN") if indexed else ()
        if indexed:
            syntax("index" not in meta,"符号模式请使用 range 指定方程族")
        case=CASES.search(s)
        if case or SIGN.search(s):
            syntax(rule in ("DEFINE","AXIOM","ALGEBRA","ADD","SUB","SUBST","CASE","MERGE")+extra,
                   "该规则不允许分段或符号函数")
        local=rule=="CASE"
        tests={}
        if rule=="SPLIT":
            syntax(set(meta)=={"id","rule"},"SPLIT 只需列出变量")
            own={clean(x.strip()) for x in s.split(",")}
            syntax(all(point_axis(common,x) or (x in common.symbols and common.symbols[x][1] in ("var","independent","const","binary","enum")) for x in own),"请列出已声明的分支变量")
        if local:
            tests=when(meta.get("when",""),active,domains)
            meta=meta.copy()
            del meta["when"]
            meta["rule"]=meta.pop("via","ALGEBRA")
            syntax(meta["rule"] in ("ALGEBRA","SUBST","ADD","SUB")+extra,"CASE 只允许精确等式规则")
        deps=[]
        for field in ("from","using","end"):
            if field in meta:
                deps.extend(meta[field].split(","))
        if "index" in meta:
            m=re.fullmatch(r"([a-zA-Z]):(\d+)\.\.(\d+)",meta["index"])
            syntax(m and 0<=int(m[3])-int(m[2])<1000,"指标范围错误")
            deps=[meta.get("from","")]+[meta.get("using","")[:-1]+str(i) for i in range(int(m[2]),int(m[3])+1)]
        if rule=="MERGE":
            syntax(set(meta)<=({"id","rule","from","over"} | ({"range"} if indexed else set())) and deps and active,"MERGE 需要已展开的工况和 from 依据")
            over=meta.get("over","all")
            drop=set(active) if over=="all" else set(map(clean,over.split(",")))
            syntax(drop and drop<=active,"只能合并已展开的变量")
        # 局部分支表示“任取一个 i 时的状态”，绝不能当作所有孔共用的状态。
        points={x for x in own | set(tests) if point_axis(common,x)}
        if indexed and rule!="SPLIT":
            syntax(all("_" not in x or point_axis(common,x) for x in own),"局部工况仅支持当前项，例如 q_i")
            syntax(rule!="MERGE" or not points,"逐孔合并请使用保留指标的符号函数")
        for ref in deps:
            require(ref in facts,"无法引用 "+ref+"，仅允许作用域内已证精确等式")
            scope,table,limited=facts[ref]
            require(not limited or local or rule=="MERGE","分支专属等式必须先合并")
            points.update(x for x in scope if point_axis(common,x))
            active.update(scope)
        if points and rule!="SPLIT":
            from indexed import RANGES
            bounds=RANGES.get(meta.get("range"))
            syntax(bounds and all(bounds[0]>=common.arrays[x[:-2]][1] for x in points),
                   "逐孔条件必须在有效方程族范围内使用，合并后才能求和")
            syntax(meta.get("range") and meta["rule"] in ("AXIOM","MERGE","ALGEBRA","ADD","SUB","SUBST"),
                   "逐孔条件必须在方程族内核验并合并，不能直接求和、取端点或递推")
        active.update(own)
        if rule=="MERGE" and over=="all":
            drop=set(active)
        states=enumerate_active()
        row["checked"]=len(states)
        result["peak_branches"]=max(result["peak_branches"],len(states))
        used,output,matched=set(),{},set()
        # 全局结论只依赖它本身出现的分支量。局部结论还受 when 限制。
        scope=tuple(sorted(own | set(tests)))
        count=0
        for w in states:
            if any(w[x]!=v for x,v in tests.items()):
                continue
            count+=1
            if rule=="SPLIT":
                continue
            row["branch"]=describe(w,domains)
            k=common.branch(w,domains) if indexed else Kernel(w,set(domains))
            k.symbols=common.symbols.copy()
            k.nonzero=common.nonzero.copy()
            k.defined=common.defined.copy()
            for ref in deps:
                keys,values,_=facts[ref]
                pair=values.get(key(w,keys))
                if pair is not None:
                    k.eqs[ref]=pair
                    matched.add(ref)
            instruction=meta
            if rule=="MERGE":
                require(len(k.eqs)==1,"合并依据缺失或重叠，命中 "+str(list(k.eqs)))
                instruction=dict(id=label,rule="ALGEBRA",**{"from":next(iter(k.eqs))})
                if indexed and "range" in meta:
                    instruction["range"]=meta["range"]
            if indexed:
                k.point_state={x[:-2]:w[x] for x in points}
                k.step_index(instruction,select(s,k,used),base)
            else:
                k.step(instruction,select(s,k,used),base)
            if label in k.eqs:
                output[key(w,scope)]=k.eqs[label]
            if count==1:
                shared=k.nonzero.copy()
            else:
                shared.intersection_update(k.nonzero)
        row.pop("branch",None)
        require(count,"不可达的 CASE 工况")
        row["checked"]=count
        if case:
            missing=set(range(1,len(list(branches(case[1])))+1))-used
            require(not missing,"不可达的分段行 "+str(sorted(missing)))
            row["case_rows"]=sorted(used)
        if rule=="MERGE":
            require(matched==set(deps) and len(set(deps))==len(deps),"合并引用重复或未命中")
            active-=drop
            facts={i:f for i,f in facts.items() if not f[2] or not drop.intersection(f[0])}
        if output:
            facts[label]=(scope,output,local)
            if not local and not active and not scope:
                common.nonzero.update(shared)
            if rule=="DEFINE":
                common.defined.update(k.defined)
        if rule=="MERGE":
            states=enumerate_active()
        row["remaining"]=len(states)
        result["steps"].append(row.copy())
    result["branches"]=len(states)
    result["branch_conditions"]=[describe(w,domains) for w in states]


def check(conditions, proof):
    result = dict(status="VERIFIED", rulebook_version="0.6.0", steps=[])
    rows = []
    for base,source in ((True,conditions),(False,proof)):
        row = {}
        try:
            count = 0
            for line,meta,s in blocks(source):
                row = dict(file="条件" if base else "推导", line=line, label=meta.get("id"), rule=meta.get("rule"), formula=s)
                for sub,expr in aligned(meta,s):
                    rows.append((base,line,sub,expr))
                count += 1
                row = {}
            syntax(count, "没有可核验的公式")
        except (Error,RecursionError,ValueError) as e:
            result["status"] = e.status if isinstance(e,Error) else "RESOURCE_LIMIT"
            row.setdefault("file", "条件" if base else "推导")
            result["first_error"] = dict(row,reason=str(e) if isinstance(e,Error) else "嵌套过深或数字过长")
            return result
    row={}
    try:
        dynamic(rows,result,row,rows[0][2].get("rule")=="PARAM")
    except (Error,ValueError,RecursionError) as e:
        result["status"]=e.status if isinstance(e,Error) else "RESOURCE_LIMIT"
        result["first_error"]=dict(row,reason=str(e) if isinstance(e,Error) else "嵌套过深或数字过长")
    return result


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("command", choices=["check","version"])
    cli.add_argument("proof", nargs="?")
    cli.add_argument("--conditions",action="append")
    cli.add_argument("--json",action="store_true")
    args = cli.parse_args()
    if args.command=="version":
        print("fcheck 0.6.0")
        return 0
    if not args.proof:
        cli.error("请指定推导文件")
    path = Path(args.proof)
    if args.conditions and len(args.conditions)!=1:
        cli.error("只能指定一个条件文件")
    cond = Path(args.conditions[0]) if args.conditions else path.with_name("conditions.md")
    try:
        syntax(path.resolve()!=cond.resolve(), "条件和推导必须分开")
        result = check(cond.read_text(encoding="utf-8-sig"), sys.stdin.read() if args.proof=="-" else path.read_text(encoding="utf-8-sig"))
    except (OSError,UnicodeError,Error) as e:
        result = dict(status="PARSE_ERROR",steps=[],first_error=dict(reason=str(e)))
    if args.json:
        print(json.dumps(result,ensure_ascii=False,indent=2))
    else:
        print("条件文件",cond)
        for r in result["steps"]:
            counts=f" [{r['checked']}→{r['remaining']}]" if r['rule'] in ("MERGE","SPLIT") else ""
            print(f"{r['file']} 第{r['line']}行 {r['label']} {r['rule']}{counts} 通过  {r['formula']}")
        if "first_error" in result:
            r=result["first_error"]
            print(result["status"], r.get("file",""),r.get("line",""),r.get("label",""),r.get("branch",""),r["reason"])
        else:
            if "parameter" in result:
                print("符号核验通过，k 为任意正整数（以所列条件成立为前提），当前工况数",result["branches"],"峰值",result["peak_branches"])
                return 0
            print("全部核验通过（以所列条件成立为前提），当前工况数",result["branches"],"峰值",result["peak_branches"])
    return {"VERIFIED":0,"PARSE_ERROR":2}.get(result["status"],1)


if __name__=="__main__":
    sys.exit(main())
