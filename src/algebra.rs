use super::*;
use E::*;
fn limit(msg: &str) -> (&'static str, String) {
    ("RESOURCE_LIMIT", msg.into())
}
pub(super) fn token() -> &'static Regex {
    rx!(&format!(r"{NAME}|[0-9]+|[()+*/^{{}}-]"))
}

impl E {
    fn depth(&self) -> usize {
        match self {
            Bin(_, a, b) => 1 + a.depth().max(b.depth()),
            F(_, a) | Pow(a, _) | Sum(_, _, a) | Product(_, _, a) | Fold(_, _, _, a) => {
                1 + a.depth()
            }
            _ => 0,
        }
    }

    // 兼容旧版 JSON 中普通表达式的诊断格式。
    fn report(&self) -> String {
        match self {
            N(x) => format!("('n', {x})"),
            V(x) => format!("('v', '{}')", x.escape_default()),
            F(t, x) => format!("('f', '{}', {})", t.escape_default(), x.report()),
            Bin(op, x, y) => format!("('{op}', {}, {})", x.report(), y.report()),
            Pow(x, p) => format!("('^', {}, {p})", x.report()),
            _ => format!("{self:?}"),
        }
    }

    pub(super) fn map_children(&self, mut f: impl FnMut(&E) -> E) -> E {
        match self {
            Bin(op, x, y) => bin(*op, f(x), f(y)),
            Pow(x, p) => Pow(Box::new(f(x)), *p),
            F(t, x) => F(t.clone(), Box::new(f(x))),
            Fold(p, i, b, x) => Fold(*p, *i, *b, Box::new(f(x))),
            Sum(b, i, x) => Sum(*b, *i, Box::new(f(x))),
            Product(b, i, x) => Product(*b, *i, Box::new(f(x))),
            _ => self.clone(),
        }
    }
    pub(super) fn all(&self, f: impl Fn(&E) -> bool + Copy) -> bool {
        f(self)
            && match self {
                Bin(_, x, y) => x.all(f) && y.all(f),
                Pow(x, _) | F(_, x) | Sum(_, _, x) | Product(_, _, x) | Fold(_, _, _, x) => {
                    x.all(f)
                }
                _ => true,
            }
    }
}
struct Parser<'a> {
    tokens: Vec<String>,
    k: &'a Kernel,
    slots: &'a Map<String, E>,
}
impl Parser<'_> {
    fn peek(&self) -> &str {
        self.tokens.last().map(String::as_str).unwrap_or("")
    }
    fn take(&mut self) -> R<String> {
        self.tokens
            .pop()
            .ok_or(("PARSE_ERROR", "期待表达式，遇到末尾".into()))
    }
    fn expect(&mut self, t: &str) -> R<()> {
        let actual = self.take()?;
        syntax(t == actual, format!("期待 {t}，遇到 {actual}"))
    }
    fn group(&mut self, left: &str, right: &str, depth: usize) -> R<E> {
        self.expect(left)?;
        let a = self.expr(0, depth + 1)?;
        self.expect(right)?;
        Ok(a)
    }
    fn expr(&mut self, min: i32, depth: usize) -> R<E> {
        if depth > 96 {
            return Err(limit("嵌套过深"));
        }
        let t = self.take()?;
        let mut a = match t.as_str() {
            "+" => self.expr(3, depth + 1)?,
            "-" => bin('*', n(-1), self.expr(3, depth + 1)?),
            "(" | "{" => {
                let a = self.expr(0, depth + 1)?;
                self.expect(if t == "(" { ")" } else { "}" })?;
                a
            }
            r"\frac" => bin(
                '/',
                self.group("{", "}", depth)?,
                self.group("{", "}", depth)?,
            ),
            _ if t.as_bytes()[0].is_ascii_digit() => {
                if t.len() > 4300 {
                    return Err(limit("数字过长"));
                }
                N(t.parse().map_err(|_| limit("数字过长"))?)
            }
            r"\sin" | r"\cos" | r"\exp" => F(t, Box::new(self.group("(", ")", depth)?)),
            _ if self.k.symbols.get(&t).map_or(false, |v| v.1 == "func") => {
                F(t, Box::new(self.group("(", ")", depth)?))
            }
            _ => {
                syntax(
                    self.k.symbols.contains_key(&t) || self.slots.contains_key(&t),
                    format!("未声明的符号或不支持的命令 {t}"),
                )?;
                syntax(
                    self.peek() != "(",
                    format!("{t} 后接括号有歧义，乘法请写 *"),
                )?;
                self.slots.get(&t).cloned().unwrap_or(V(t))
            }
        };
        // 括号内生成的子树也计入深度，避免多段长表达式叠加耗尽栈。
        let mut size = a.depth();
        if size > 128 {
            return Err(limit("表达式过深"));
        }
        loop {
            let op = self.peek();
            let prec = match op {
                "" | ")" | "}" => break,
                "+" | "-" => 1,
                "^" => 4,
                _ => 2,
            };
            if prec < min {
                break;
            }
            size += 1;
            if size > 128 {
                return Err(limit("表达式过深"));
            }
            if op == "^" {
                self.take()?;
                let braces = self.peek() == "{";
                if braces {
                    self.take()?;
                }
                let p = self.take()?;
                // k is positive only in PARAM mode. Treat a fixed scalar power
                // as repeated multiplication with no free array index.
                if self.k.symbols.get(&p).map(|v| v.1.as_str()) == Some("parameter") {
                    syntax(
                        a.all(|t| !matches!(t, Sum(..) | Product(..) | Fold(..))),
                        "规模参数次幂暂不支持以求和或连乘为底数",
                    )?;
                    let lo = if braces && self.peek() == "+" {
                        self.take()?;
                        self.expect("1")?;
                        0
                    } else {
                        1
                    };
                    if braces {
                        self.expect("}")?;
                    }
                    syntax(self.peek() != "^", "连续幂必须加括号")?;
                    a = aggregate(
                        true,
                        'P',
                        family_span((lo, 0, p.chars().next().unwrap())),
                        a,
                    );
                    continue;
                }
                let exp = p.parse::<u32>().unwrap_or(33);
                syntax(
                    exp <= 32 && (braces || p.len() == 1),
                    "仅支持 0 到 32 的整数幂",
                )?;
                if braces {
                    self.expect("}")?
                }
                syntax(self.peek() != "^", "连续幂必须加括号")?;
                a = Pow(Box::new(a), exp);
            } else {
                let operator = if matches!(op, "+" | "-" | "*" | "/") {
                    self.take()?.chars().next().unwrap()
                } else {
                    syntax(!op.as_bytes()[0].is_ascii_digit(), "数字前请写乘号")?;
                    '*'
                };
                let rhs = self.expr(prec + 1, depth + 1)?;
                size = size.max(1 + rhs.depth());
                if size > 128 {
                    return Err(limit("表达式过深"));
                }
                a = bin(operator, a, rhs)
            }
        }
        Ok(a)
    }
}
impl Kernel {
    pub(super) fn parse(&self, s: &str) -> R<E> {
        self.parse_slots(s, &Map::new())
    }
    pub(super) fn parse_slots(&self, s: &str, slots: &Map<String, E>) -> R<E> {
        let s = s
            .replace(r"\left(", " (")
            .replace(r"\right)", " )")
            .replace(r"\,", " ");
        let s = rx!(r"\\(?:cdot|times)\b").replace_all(&s, "*");
        let mut tokens = vec![];
        for part in s.split_whitespace() {
            let mut end = 0;
            for t in token().find_iter(part) {
                if t.start() != end {
                    return Err(("PARSE_ERROR", format!("无法解析 {part}")));
                }
                tokens.push(clean(t.as_str()));
                end = t.end();
            }
            syntax(
                end == part.len() && !rx!(r"_[a-zA-Z0-9][0-9]").is_match(part),
                format!("无法解析 {part}"),
            )?;
        }
        tokens.reverse();
        let mut parser = Parser {
            tokens,
            k: self,
            slots,
        };
        let tree = parser.expr(0, 0)?;
        syntax(parser.tokens.is_empty(), "多余的括号")?;
        Ok(tree)
    }
    pub(super) fn lookup(&self, label: &str) -> R<Eqn> {
        self.eqs.get(label).cloned().ok_or_else(|| {
            (
                "INVALID_STEP",
                format!("无法引用 {label}，仅允许先前的精确等式"),
            )
        })
    }
    pub(super) fn specialize(&self, a: &E) -> E {
        if let V(x) = a {
            if let Some(&v) = self.state.get(x) {
                if v == 0 || self.binary.contains(x) {
                    return n(v);
                }
            }
        }
        a.map_children(|x| self.specialize(x))
    }
    pub(super) fn nz(&self, a: &E) -> R<bool> {
        if let V(x) = a {
            if let Some(&v) = self.state.get(x) {
                return Ok(v != 0);
            }
        }
        if !self.binary.is_empty() && matches!(a, Bin('+' | '-', _, _)) {
            let value = self.specialize(a);
            if value.all(|t| matches!(t, N(_) | Bin('+' | '-' | '*', _, _) | Pow(..))) {
                return Ok(!same(&value, &n(0))?);
            }
        }
        if self.nonzero.contains(a) && !self.forced_zero(a) {
            return Ok(true);
        }
        match a {
            Bin('*' | '/', x, y) => Ok(self.nz(x)? && self.nz(y)?),
            Pow(x, _) => self.nz(x),
            _ => Ok(self.excludes_zero(a)),
        }
    }
    pub(super) fn dim(&self, a: &E, fresh: Option<&str>) -> R<Dim> {
        Ok(match a {
            N(_) => ZERO,
            Index(_) => ZERO,
            Cell(x, _) => self.arrays[x].0,
            Fold(_, _, _, _) => return Err(("PARSE_ERROR", "复合量纲需用符号模式".into())),
            Item(x, ..) => {
                if x.starts_with('@') {
                    ZERO
                } else {
                    self.arrays[x].0
                }
            }
            Sum(_, _, x) => self.dim(x, None)?,
            Product(_, _, x) => {
                require(self.dim(x, None)? == ZERO, "连乘项必须无量纲")?;
                ZERO
            }
            ProductKey(..) => ZERO,
            V(x) => {
                let (d, kind, _) = &self.symbols[x];
                require(
                    kind != "derived" || self.defined.contains(x) || Some(x.as_str()) == fresh,
                    format!("{x} 尚未定义"),
                )?;
                *d
            }
            F(t, x) => {
                let (d, arg) = self
                    .symbols
                    .get(t)
                    .map(|v| (v.0, v.2))
                    .unwrap_or((ZERO, ZERO));
                require(
                    self.dim(x, None)? == arg,
                    format!("函数 {t} 的参数量纲错误"),
                )?;
                d
            }
            Pow(x, p) => {
                let mut d = self.dim(x, None)?;
                if *p == 0 && !self.nz(x)? {
                    return Err(("MISSING_CONDITION", "零次幂需要非零底数".into()));
                }
                for v in &mut d {
                    *v = v
                        .checked_mul(*p as i64)
                        .ok_or_else(|| limit("量纲指数过大"))?
                }
                d
            }
            Bin(op, x, y) => {
                let d = self.dim(x, None)?;
                let e = self.dim(y, None)?;
                if matches!(op, '+' | '-') {
                    require(
                        d == e || literal_zero(x) || literal_zero(y),
                        "加减项量纲不一致",
                    )?;
                    if literal_zero(x) {
                        e
                    } else {
                        d
                    }
                } else {
                    if *op == '/' && !self.nz(y)? {
                        return Err((
                            "MISSING_CONDITION",
                            format!("缺少非零条件，分母为 {}", y.report()),
                        ));
                    }
                    combine(d, e, if *op == '*' { 1 } else { -1 })?
                }
            }
            Range(_) => return Err(("PARSE_ERROR", "量纲检查遇到内部求和项".into())),
        })
    }
}
pub(super) fn literal_zero(a: &E) -> bool {
    fn zero(t: &E) -> bool {
        match t {
            N(x) => x.is_zero(),
            Bin('*', x, y) => zero(x) || zero(y),
            _ => false,
        }
    }
    a.all(|t| matches!(t, N(_) | Bin('*', _, _))) && zero(a)
}
pub(super) fn dimension(s: &str) -> R<Dim> {
    let mut d = ZERO;
    if s == "1" {
        return Ok(d);
    }
    let mut end = 0;
    for c in rx!(r"([MLTΘ])(?:\^(-?[0-9]+))?").captures_iter(s) {
        let m = c.get(0).unwrap();
        syntax(m.start() == end, "量纲格式错误")?;
        end = m.end();
        let i = match &c[1] {
            "M" => 0,
            "L" => 1,
            "T" => 2,
            _ => 3,
        };
        let v = c
            .get(2)
            .map_or("1", |x| x.as_str())
            .parse()
            .map_err(|_| limit("量纲指数过大"))?;
        d[i] = d[i].checked_add(v).ok_or_else(|| limit("量纲指数过大"))?;
    }
    syntax(end == s.len() && end > 0, "量纲格式错误")?;
    Ok(d)
}
pub(super) fn combine(mut x: Dim, y: Dim, sign: i64) -> R<Dim> {
    for i in 0..4 {
        x[i] = if sign == 1 {
            x[i].checked_add(y[i])
        } else {
            x[i].checked_sub(y[i])
        }
        .ok_or_else(|| limit("量纲指数过大"))?
    }
    Ok(x)
}
// 按因子排序合并同类项。普通模式分开保存分子和分母，比较时交叉相乘。
pub(super) fn add(mut p: Poly, q: Poly, sign: i32) -> Poly {
    for (k, v) in q {
        *p.entry(k).or_default() += if sign == 1 { v } else { -v }
    }
    p.retain(|_, v| !v.is_zero());
    p
}
pub(super) fn mul(p: &Poly, q: &Poly) -> R<Poly> {
    if p.len().saturating_mul(q.len()) > 50000 {
        return Err(limit("多项式展开过大"));
    }
    let mut r = Poly::new();
    for (a, x) in p {
        for (b, y) in q {
            if a.len() + b.len() > 256 {
                return Err(limit("多项式次数过高"));
            }
            let mut k = a.clone();
            k.extend_from_slice(b);
            k.sort();
            let v = r.entry(k).or_default();
            *v += x * y;
            if v.numer().bits() > 16384 || v.denom().bits() > 16384 {
                return Err(limit("系数过大"));
            }
        }
    }
    r.retain(|_, v| !v.is_zero());
    Ok(r)
}
pub(super) fn rational(a: &E) -> R<(Poly, Poly)> {
    let unit = || Poly::from([(vec![], Q::one())]);
    Ok(match a {
        N(v) => (
            if v.is_zero() {
                Poly::new()
            } else {
                Poly::from([(vec![], Q::from_integer(v.clone()))])
            },
            unit(),
        ),
        Bin(op, l, r) => {
            let (p, q) = rational(l)?;
            let (x, y) = rational(r)?;
            match op {
                '+' | '-' => (
                    add(mul(&p, &y)?, mul(&q, &x)?, if *op == '+' { 1 } else { -1 }),
                    mul(&q, &y)?,
                ),
                '*' => (mul(&p, &x)?, mul(&q, &y)?),
                _ => (mul(&p, &y)?, mul(&q, &x)?),
            }
        }
        Pow(t, k) => {
            let (p, q) = rational(t)?;
            let (mut x, mut y) = (unit(), unit());
            for _ in 0..*k {
                x = mul(&x, &p)?;
                y = mul(&y, &q)?
            }
            (x, y)
        }
        _ => (Poly::from([(vec![a.clone()], Q::one())]), unit()),
    })
}
pub(super) fn same(a: &E, b: &E) -> R<bool> {
    let (p, q) = rational(a)?;
    let (x, y) = rational(b)?;
    Ok(mul(&p, &y)? == mul(&q, &x)?)
}

// Keep diagnostics bounded. Omit complex atoms rather than printing an ambiguous expression.
pub(super) fn difference(actual: &E, expected: &E) -> Option<String> {
    let (a, b) = rational(actual).ok()?;
    let (c, d) = rational(expected).ok()?;
    let diff = add(mul(&a, &d).ok()?, mul(&b, &c).ok()?, -1);
    if diff.len() > 12 {
        return None;
    }
    let mut text = String::new();
    for (factors, coeff) in diff {
        if factors.len() > 24 || coeff.numer().bits() > 256 {
            return None;
        }
        let mut value = coeff.to_string();
        if value.starts_with('-') {
            text.push('-');
            value.remove(0);
        } else if !text.is_empty() {
            text.push('+');
        }
        let mut terms = Vec::new();
        if factors.is_empty() || value != "1" {
            terms.push(value);
        }
        for factor in factors {
            if let V(name) = factor {
                terms.push(name)
            } else {
                return None;
            }
        }
        text.push_str(&terms.join("*"));
        if text.len() > 256 {
            return None;
        }
    }
    Some(text)
}
