"""任意正整数 k 的一维方程族。以形式和及其首尾修正项核验等式。"""
import re
from fractions import Fraction
from fcheck import (Kernel, Parser, ZERO, NIL, add, mul, dimension,
                    require, syntax, literal_zero)

# (下限, 上限相对 k 的偏移)，保证即便 k=1 也至少是空和。
FULL = (1, 0)
RANGES = {"0..k": (0, 0), "1..k": FULL, "2..k": (2, 0),
          "0..k-1": (0, -1), "1..k-1": (1, -1)}
SUM = re.compile(r"\\sum_\{([a-z])=([012])\}\^(?:\{(k(?:-1)?)\}|(k))\s*\(")
ITEM = re.compile(r"(@?[A-Za-z])_(?:\{([a-z]|[01]|[a-z][+-]1)\}|([a-z01]))(?![0-9])")


def transform(a, fn):
    if a[0] == "item":
        return fn(a)
    return tuple(transform(t,fn) if isinstance(t,tuple) else t for t in a)


def shift(a,base,offset):
    def at(t):
        return ("item",t[1],base,t[3]+offset) if t[2]=="i" else t
    return transform(a,at)


def atom(t, coefficient=1):
    return {(t,):coefficient}


class Indexed(Kernel):
    def __init__(self):
        super().__init__({},set())
        self.arrays={}
        self.descending=set()
        self.records=self.eqs
        self.point_state={}

    def branch(self,state,domains):
        k=Indexed()
        k.arrays=self.arrays
        k.descending=self.descending
        k.state=state
        k.binary=set(domains)
        return k

    def dim(self,a,fresh=None):
        if a[0]=="item":
            return ZERO if a[1].startswith("@") else self.arrays[a[1]][0]
        if a[0]=="sum":
            return self.dim(a[3])
        return super().dim(a,fresh)

    def parse_expr(self,s,scope=None,index="i"):
        syntax("Z_" not in s and "\\" not in s.replace(r"\sum","").replace(r"\frac","")
               .replace(r"\cdot","").replace(r"\times",""),"不支持的命令或保留符号 Z_")
        slots={}
        def slot(t):
            key="Z_"+str(len(slots))
            slots[key]=t
            return " Z_{"+key[2:]+"} "
        def item(m):
            name=m[1].lstrip("@")
            syntax(name in self.arrays,"未声明序列 "+name)
            sub=m[2] or m[3]
            base=sub[0]
            off=int(sub[1:] or "0")
            start=self.arrays[name][1]
            if base.isdigit():
                base,off="n",int(base)
                valid=start<=off<=1
            elif base=="k":
                valid=start<=1+off and off<=0
            else:
                syntax(scope and base==index,"下标未绑定 "+sub)
                base="i"
                valid=scope[0]+off>=start and scope[1]+off<=0
            require(valid,"下标越界 "+m[0])
            return slot(("item",m[1],base,off))

        # 先隔离完整求和范围，防止哑指标泄漏到求和号外。
        parts=[]
        while (m:=SUM.search(s)):
            syntax(scope is None,"暂不支持嵌套求和或族内求和")
            lo,hi=int(m[2]),(-1 if m[3]=="k-1" else 0)
            syntax((lo,hi) in RANGES.values(),"求和范围必须对所有正整数 k 有效")
            syntax(m[1] not in self.symbols and m[1] not in self.arrays,"求和指标遮蔽已有符号")
            pos,depth=m.end(),1
            while pos<len(s) and depth:
                depth+=(s[pos]=="(")-(s[pos]==")")
                pos+=1
            syntax(depth==0,"求和体括号未闭合")
            body=self.parse_expr(s[m.end():pos-1],(lo,hi),m[1])
            parts.extend([ITEM.sub(item,s[:m.start()]),slot(("sum",lo,hi,body))])
            s=s[pos:]
        parts.append(ITEM.sub(item,s))
        symbols={**self.symbols,**{n:(ZERO,"var",ZERO) for n in slots}}
        tree=Parser("".join(parts),symbols).parse()

        def expand(a):
            if a[0]=="v" and a[1] in slots:
                return slots[a[1]]
            syntax(a[0]!="f","当前仅支持多项式")
            if a[0]=="/":
                syntax(a[2][0]=="n" and a[2][1]>0,"仅允许正整数分母")
            if a[0]=="^":
                syntax(a[2]>0,"幂指数必须为正")
            return tuple(expand(x) if isinstance(x,tuple) else x for x in a)
        return expand(tree)

    def reduce(self,p):
        # 同一非增二值序列若有多个相对下标，乘积等于最右一项。
        out={}
        for term,c in p.items():
            rest,latest=[],{}
            for t in term:
                if t[0]=="item" and t[1] in self.descending:
                    key=t[1:3]
                    latest[key]=max(t,latest.get(key,t))
                else:
                    rest.append(t)
            key=tuple(sorted(rest+list(latest.values())))
            out[key]=out.get(key,0)+c
        return {t:c for t,c in out.items() if c}

    def summation(self,p,lo,hi):
        out={}
        for term,c in p.items():
            moving=tuple(t for t in term if t[0]=="item" and t[2]=="i")
            fixed=tuple(t for t in term if t not in moving)
            if not moving:
                # 项数 k+hi-lo+1
                piece=add(atom(("v","k")),{():hi-lo+1})
            else:
                offset=min(t[3] for t in moving)
                pattern=tuple(shift(t,"i",-offset) for t in moving)
                start=max(0,max(self.arrays[t[1].lstrip("@")][1]-t[3] for t in pattern))
                end=-max(t[3] for t in pattern)
                # 同一相对下标模式以最大公共合法区间为基准，扣除缺少的首尾项。
                piece=atom(("range",pattern))
                for n in range(start,lo+offset):
                    piece=add(piece,{tuple(shift(t,"n",n) for t in pattern):1},-1)
                for n in range(hi+offset+1,end+1):
                    piece=add(piece,{tuple(shift(t,"k",n) for t in pattern):1},-1)
            out=add(out,mul({fixed:c},piece))
        return self.reduce(out)

    def poly(self,a):
        op=a[0]
        if op=="n":
            return {():a[1]} if a[1] else {}
        if op=="item" and a[2:]==("i",0):
            name=a[1].lstrip("@")
            if name in self.point_state:
                val=self.point_state[name]
                if val==0:
                    return {}
                if a[1].startswith("@") or name in self.descending:
                    return {():val}
        if op=="v" and a[1] in self.state and (a[1] in self.binary or self.state[a[1]]==0):
            value=self.state[a[1]]
            return {():value} if value else {}
        if op in ("v","item"):
            return atom(a)
        if op=="sum":
            return self.summation(self.poly(a[3]),a[1],a[2])
        x=self.poly(a[1])
        if op in ("+","-"):
            return add(x,self.poly(a[2]),1 if op=="+" else -1)
        if op=="/":
            return {k:Fraction(v,a[2][1]) for k,v in x.items()}
        if op=="^":
            r={():1}
            for _ in range(a[2]):
                r=self.reduce(mul(r,x))
            return r
        return self.reduce(mul(x,self.poly(a[2])))

    def equal(self,a,b,message):
        p,q=self.poly(a),self.poly(b)
        require(p==q or p=={t:-v for t,v in q.items()},message)

    def step_index(self,m,s,base):
        label,rule=m.get("id",""),m.get("rule","")
        syntax(re.fullmatch(r"[A-Za-z]\w*",label) and label not in self.ids,"标签重复或非法")
        self.ids.add(label)
        fields={"PARAM":"","DECLARE":"dim","ARRAY":"dim start kind","AXIOM":"range",
                "ALGEBRA":"range from","ADD":"range from","SUB":"range from",
                "SUBST":"range from using direction","SUM":"from","AT":"from at","CHAIN":"range from end"}
        syntax(rule in fields and set(m)<={"id","rule",*fields[rule].split()},"符号模式不支持该规则或参数")
        syntax(base==(rule in ("PARAM","DECLARE","ARRAY","AXIOM")),"规则所在文件不正确")
        if rule=="PARAM":
            syntax(s=="k" and len(self.ids)==1,"首条条件须为正整数参数 k")
            self.symbols["k"]=(ZERO,"parameter",ZERO)
            return
        if rule in ("ARRAY","DECLARE"):
            syntax(re.fullmatch("[A-Za-z]",s) and s!="i" and s not in self.symbols
                   and s not in self.arrays and "dim" in m,"名字重复、缺少量纲或名称非法")
            dim=dimension(m["dim"])
            if rule=="DECLARE":
                self.symbols[s]=(dim,"var",ZERO)
            else:
                syntax(m.get("start") in ("0","1") and m.get("kind","real") in ("real","descending_binary"),
                       "序列需要 start=0 或 1，可选 kind=descending_binary")
                self.arrays[s]=(dim,int(m["start"]))
                if m.get("kind")=="descending_binary":
                    syntax(dim==ZERO,"二值序列必须无量纲")
                    self.descending.add(s)
            return
        bounds=m.get("range")
        syntax(bounds is None or bounds in RANGES,"指标范围非法")
        scope=RANGES.get(bounds)
        syntax("@" not in s,"保留符号 @")
        s=re.sub(r"\\(?:operatorname\{sgn\}|sgn)\s*\(\s*(-?)\s*([A-Za-z]_(?:\{[a-z01](?:[+-]1)?\}|[a-z01]))\s*\)",
                 lambda m:"(-@"+m[2]+")" if m[1] else "@"+m[2],s)
        # 求和上下限中的等号不充当方程等号。
        parts=re.split(r"(?<!\\sum_\{[a-z])=",s)
        syntax(len(parts)==2,"要求唯一的方程等号")
        a,b=(self.parse_expr(x,scope) for x in parts)
        da,db=self.dim(a),self.dim(b)
        require(da==db or literal_zero(a) or literal_zero(b),"两侧量纲不一致")
        residual=("-",a,b)

        def get(ref):
            require(ref in self.records,"找不到已证方程 "+ref)
            return self.records[ref]

        if rule=="SUBST":
            src,l,r=get(m.get("from",""))
            use,x,y=get(m.get("using",""))
            syntax(src==scope and m.get("direction","lr") in ("lr","rl"),"代入范围或方向错误")
            if m.get("direction")=="rl":
                x,y=y,x
            if use and scope:
                syntax(scope==use,"方程族代入必须在相同指标区间内进行")
            counts={x:0}
            def sub(t,bound=scope):
                if t[0]=="sum":
                    return ("sum",t[1],t[2],sub(t[3],t[1:3]))
                if t==x and (not use or bound==use):
                    counts[x]+=1
                    return y
                return tuple(sub(v,bound) if isinstance(v,tuple) else v for v in t)
            require((sub(l),sub(r))==(a,b) and counts[x]>0,"代入结构或次数不符")
        elif rule=="CHAIN":
            # G(k)=0 且 G(i-1)-G(i)=0 对 2..k 成立，从末端逐项向上推出 G(i)=0。
            # k=1 只需末端。方程族中仅相对指标变动，常量和绝对端点不动。
            src,x,y=get(m.get("from",""))
            end,u,v=get(m.get("end",""))
            syntax(scope==FULL and src in (FULL,(2,0)) and end is None,
                   "CHAIN 需要 1..k 的结论、相邻方程族和无自由指标的末端式")
            self.equal(shift(residual,"k",0),("-",u,v),"末端条件不成立")
            self.equal(("-",shift(residual,"i",-1),residual),("-",x,y),"相邻残差不成立")
        elif rule!="AXIOM":
            refs=m.get("from","").split(",") if "from" in m else []
            if rule in ("ADD","SUB"):
                syntax(len(refs)>=2,"至少需要两条依据")
                target=None
                for ref in refs:
                    src,x,y=get(ref)
                    syntax(src==scope,"方程族范围不一致")
                    part=("-",x,y)
                    target=part if target is None else ("+" if rule=="ADD" else "-",target,part)
                self.dim(target)
            elif rule=="SUM":
                src,x,y=get(m.get("from",""))
                syntax(src,"求和需要方程族")
                target=("sum",*src,("-",x,y))
            elif rule=="AT":
                src,x,y=get(m.get("from",""))
                at=m.get("at")
                syntax(src and at in ("0","1","k"),"仅支持取 0、1、k")
                require((src[1]==0 and src[0]<=1) if at=="k" else
                        src[0]<=int(at)<=1+src[1],"端点超出方程族范围")
                target=shift(("-",x,y),"k" if at=="k" else "n",0 if at=="k" else int(at))
            elif refs:
                src,x,y=get(m["from"])
                syntax(src==scope,"不能变更方程族范围")
                target=("-",x,y)
            else:
                target=NIL
            self.equal(residual,target,"符号残差不一致，请核对下标、边界项与系数")
        self.records[label]=(scope,a,b)
