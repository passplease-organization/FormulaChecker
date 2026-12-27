//! 任意正整数 k 的方程族、多重求和、连乘及相邻递推。
use super::*;

// (下限, 上限相对 k 的偏移)。k=1 时允许空和。
const FULL: Family = (1, 0, 'k');
pub(super) fn bounds(s: &str) -> Option<Family> {
    let c = rx!(r"^([012])\.\.([a-z])(-1)?$").captures(s)?;
    let lo = c[1].parse().ok()?;
    let hi = if c.get(3).is_some() { -1 } else { 0 };
    (lo <= hi + 2).then(|| (lo, hi, c[2].chars().next().unwrap()))
}

fn shift(a: &E, base: char, offset: i32) -> E {
    match a {
        E::Item(name, 'i', i) => E::Item(name.clone(), base, i + offset),
        _ => a.map_children(|x| shift(x, base, offset)),
    }
}

fn rebind(t: E, id: char) -> E {
    match t {
        E::Item(name, b, i) if b == id => E::Item(name, 'i', i),
        _ => t,
    }
}

pub(super) fn atom(a: E) -> Poly {
    Map::from([(vec![a], Q::one())])
}
pub(super) fn constant(x: BigInt) -> Poly {
    if x.is_zero() {
        Poly::new()
    } else {
        Map::from([(vec![], Q::from_integer(x))])
    }
}

// 用内部槽位复用普通表达式解析器。外部输入不能引用这些槽位。
fn slot(slots: &mut Map<String, E>, value: E) -> String {
    let id = slots.len();
    slots.insert(format!("Z_{id}"), value);
    format!(" Z_{{{id}}} ")
}

impl Kernel {
    fn items(&self, s: &str, bindings: &[Axis], slots: &mut Map<String, E>) -> R<String> {
        let mut out = String::new();
        let mut pos = 0;
        for c in rx!(r"(@?[A-Za-z])_(?:\{([a-z01],?[a-z01]|[a-z](?:[+-]1)?|[01])\}|([a-z01]))")
            .captures_iter(s)
        {
            let m = c.get(0).unwrap();
            syntax(
                !s[m.end()..].starts_with(|x: char| x.is_ascii_digit()),
                "下标格式错误",
            )?;
            out.push_str(&s[pos..m.start()]);
            pos = m.end();
            let name = c[1].trim_start_matches('@');
            let start = self
                .arrays
                .get(name)
                .ok_or_else(|| ("PARSE_ERROR", format!("未声明序列 {name}")))?
                .1;
            let sub = c.get(2).or_else(|| c.get(3)).unwrap().as_str();
            if self.shapes.contains_key(name) {
                syntax(!c[1].starts_with('@'), "shape 数组暂不支持符号函数")?;
                out.push_str(&slot(slots, self.grid(name, sub, bindings)?));
                continue;
            }
            syntax(
                !sub.contains(',') && (sub.len() == 1 || sub.len() == 3),
                "一维序列需要单个下标",
            )?;
            let offset = match &sub[1..] {
                "+1" => 1,
                "-1" => -1,
                _ => 0,
            };
            let (base, i, valid) = match &sub[..1] {
                "0" => ('n', 0, start == 0),
                "1" => ('n', 1, true),
                "k" => ('k', offset, start <= 1 + offset && offset <= 0),
                var => {
                    let axis = bindings
                        .iter()
                        .find(|x| var.starts_with(x.name))
                        .ok_or_else(|| ("PARSE_ERROR", format!("下标未绑定 {sub}")))?;
                    (
                        axis.id,
                        offset,
                        axis.size == 'k' && axis.min + offset >= start && axis.delta + offset <= 0,
                    )
                }
            };
            require(valid, format!("下标越界 {}", m.as_str()))?;
            out.push_str(&slot(slots, E::Item(c[1].into(), base, i)));
        }
        out.push_str(&s[pos..]);
        let mut result = String::new();
        let mut end = 0;
        for t in token().find_iter(&out) {
            if let Some(x) = bindings
                .iter()
                .find(|x| t.as_str().len() == 1 && t.as_str().starts_with(x.name))
            {
                result.push_str(&out[end..t.start()]);
                result.push_str(&slot(slots, E::Index(x.id)));
                end = t.end();
            }
        }
        result.push_str(&out[end..]);
        Ok(result)
    }

    fn parse_indexed(&self, s: &str, scope: Option<Family>, index: &str) -> R<E> {
        let mut bindings = Vec::new();
        if let Some(span) = scope {
            bindings.push(Axis::family(span, index.chars().next().unwrap()));
        }
        self.aggregate_expr(s, &mut bindings)
    }
    fn aggregate_expr(&self, mut s: &str, bindings: &mut Vec<Axis>) -> R<E> {
        syntax(
            !s.contains("Z_")
                && !rx!(r"\\(?:sum|prod|frac|cdot|times)")
                    .replace_all(s, "")
                    .contains('\\'),
            "不支持的命令或保留符号 Z_",
        )?;
        let mut slots = Map::new();
        let mut parts = String::new();
        // 先隔离完整求和或连乘体，防止哑指标泄漏。
        while let Some(c) =
            rx!(r"\\(?:sum|prod)_\{([a-z])=([012a-z])\}\^(?:\{([a-z](?:-1)?)\}|([a-z]))\s*\(")
                .captures(s)
        {
            if bindings.len() >= 8 {
                return Err(("RESOURCE_LIMIT", "指标嵌套超过 8 层".into()));
            }
            let name = c[1].chars().next().unwrap();
            syntax(!bindings.iter().any(|b| b.name == name), "指标遮蔽外层绑定")?;
            let id = (b'A' + bindings.len() as u8) as char;
            let product = c[0].starts_with(r"\prod");
            let hi = c.get(3).unwrap_or_else(|| c.get(4).unwrap()).as_str();
            let (axis, span) = self.axis(bindings, name, id, c[2].chars().next().unwrap(), hi)?;
            syntax(
                !self.symbols.contains_key(&c[1]) && !self.arrays.contains_key(&c[1]),
                "指标遮蔽已有符号",
            )?;
            let m = c.get(0).unwrap();
            let tail = &s[m.end()..];
            let mut depth = 1;
            let end = tail
                .bytes()
                .position(|b| {
                    match b {
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .ok_or(("PARSE_ERROR", "求和或连乘体括号未闭合".into()))?;
            bindings.push(axis);
            let body = self.aggregate_expr(&tail[..end], bindings)?;
            bindings.pop();
            parts.push_str(&self.items(&s[..m.start()], bindings, &mut slots)?);
            let node = aggregate(product, id, span, body);
            parts.push_str(&slot(&mut slots, node));
            s = &tail[end + 1..];
        }
        parts.push_str(&self.items(s, bindings, &mut slots)?);
        let tree = self.parse_slots(&parts, &slots)?;
        syntax(tree.all(|t| !matches!(t, E::F(..))), "当前仅支持多项式")?;
        syntax(
            tree.all(|t| match t {
                E::Bin('/', _, y) => matches!(y.as_ref(),E::N(n) if n>&BigInt::zero()),
                _ => true,
            }),
            "仅允许正整数分母",
        )?;
        syntax(tree.all(|t| !matches!(t, E::Pow(_, 0))), "幂指数必须为正")?;
        Ok(tree)
    }

    pub(super) fn reduce(&self, p: Poly) -> Poly {
        if self.descending.is_empty() {
            return p;
        }
        let mut out = Poly::new();
        for (mut term, c) in p {
            // 因子有序，非增二值序列中相同基准的多个因子只保留最右项。
            term.reverse();
            term.dedup_by(|a, b| {
                matches!((a, b), (E::Item(x, i, _), E::Item(y, j, _))
                    if i == j && x == y && self.descending.contains(x))
            });
            term.reverse();
            *out.entry(term).or_default() += c;
        }
        out.retain(|_, v| !v.is_zero());
        out
    }

    pub(super) fn summation(&self, p: Poly, (lo, hi): Bounds, id: char) -> R<Poly> {
        let mut out = Poly::new();
        for (term, c) in p {
            let (moving, fixed): (Vec<_>, Vec<_>) = term
                .into_iter()
                .partition(|t| matches!(t, E::Item(_, b, _) if *b==id));
            let moving: Vec<_> = moving.into_iter().map(|t| rebind(t, id)).collect();
            let offset = moving
                .iter()
                .filter_map(|t| match t {
                    E::Item(_, _, i) => Some(*i),
                    _ => None,
                })
                .min();
            let piece = if let Some(off) = offset {
                // 按相对下标归一化，用最大合法区间的形式和扣除缺少的首尾项。
                let pattern: Vec<_> = moving.iter().map(|t| shift(t, 'i', -off)).collect();
                let (mut start, mut end) = (0, 0);
                for t in &pattern {
                    if let E::Item(name, _, i) = t {
                        start = start.max(self.arrays[name.trim_start_matches('@')].1 - i);
                        end = end.min(-i);
                    }
                }
                let mut part = atom(E::Range(pattern.clone()));
                for (base, indices) in [('n', start..lo + off), ('k', hi + off + 1..end + 1)] {
                    for i in indices {
                        let edge = pattern.iter().map(|t| shift(t, base, i)).collect();
                        *part.entry(edge).or_default() -= Q::one();
                    }
                }
                part
            } else {
                add(atom(E::V("k".into())), constant((hi - lo + 1).into()), 1)
            };
            out = add(out, mul(&Map::from([(fixed, c)]), &piece)?, 1);
        }
        Ok(self.reduce(out))
    }

    // A product of a monomial factors into products of its atoms. No division
    // by endpoints: a zero factor must never permit cancellation.
    pub(super) fn product(&self, t: &E, span: Bounds, id: char, head: bool) -> R<Poly> {
        if let E::Bin('*', a, b) = t {
            let left = self.product(a, span, id, head)?;
            let right = self.product(b, span, id, head)?;
            return Ok(self.reduce(mul(&left, &right)?));
        }
        let p = self.expand(t, head)?;
        let mut body = Poly::new();
        for (term, c) in p {
            let mut key: Vec<_> = term.into_iter().map(|v| rebind(v, id)).collect();
            key.sort();
            body.insert(key, c);
        }
        if body.len() != 1 {
            return self.product_block(body, span, head);
        }
        let (term, c) = body.into_iter().next().unwrap();
        let mut out = constant(1.into());
        if c != Q::one() {
            out = self.product_block(Map::from([(vec![], c)]), span, head)?;
        }
        for factor in term {
            let (v, range) = match factor {
                E::Item(name, 'i', off) => (E::Item(name, 'i', 0), (span.0 + off, span.1 + off)),
                v => (v, span),
            };
            out = self.reduce(mul(&out, &self.product_block(atom(v), range, head)?)?);
        }
        Ok(out)
    }

    fn product_block(&self, p: Poly, (mut lo, mut hi): Bounds, head: bool) -> R<Poly> {
        if p == constant(1.into()) {
            return Ok(p);
        }
        if p.is_empty() && lo <= hi + 1 {
            return Ok(p);
        }
        // Index-independent factors depend only on the number of terms.
        let fixed = !p.keys().flatten().any(|x| matches!(x, E::Item(_, 'i', _)));
        if fixed {
            lo -= hi;
            hi = 0;
        }
        let mut out = constant(1.into());
        // Leave k-1 factors formal, including the empty product when k=1.
        while lo <= hi + 1 {
            let (base, offset) = if (head && lo > 0) || (!head && lo == 0) {
                let n = lo;
                lo += 1;
                ('n', n)
            } else {
                let n = hi;
                hi -= 1;
                ('k', n)
            };
            let mut edge = Poly::new();
            for (term, c) in &p {
                let mut key: Vec<_> = term.iter().map(|t| shift(t, base, offset)).collect();
                key.sort();
                *edge.entry(key).or_default() += c;
            }
            edge.retain(|_, v| !v.is_zero());
            out = self.reduce(mul(&out, &edge)?);
        }
        let core = if fixed { (2, 0) } else { (lo, hi) };
        Ok(self.reduce(mul(&out, &atom(E::ProductKey(core, p.into())))?))
    }

    pub(super) fn poly(&self, a: &E) -> R<Poly> {
        self.expand(a, false)
    }

    pub(super) fn expand(&self, a: &E, head: bool) -> R<Poly> {
        Ok(match a {
            E::N(x) => constant(x.clone()),
            E::Item(name, 'i', 0) => {
                let key = name.trim_start_matches('@');
                match self.point_state.get(key) {
                    Some(&v)
                        if v == 0 || name.starts_with('@') || self.descending.contains(key) =>
                    {
                        constant(v.into())
                    }
                    _ => atom(a.clone()),
                }
            }
            E::V(name) => match self.state.get(name) {
                Some(&v) if v == 0 || self.binary.contains(name) => constant(v.into()),
                _ => atom(a.clone()),
            },
            E::Item(..) | E::Cell(..) | E::Index(_) => atom(a.clone()),
            E::Fold(p, id, span, t) => self.fold(*p, *id, *span, t, head)?,
            E::Sum(span, id, t) => {
                self.fold(false, *id, family_span((span.0, span.1, 'k')), t, head)?
            }
            E::Product(span, id, t) => {
                self.fold(true, *id, family_span((span.0, span.1, 'k')), t, head)?
            }
            E::Pow(t, n) => {
                let x = self.expand(t, head)?;
                let mut p = constant(1.into());
                for _ in 0..*n {
                    p = self.reduce(mul(&p, &x)?)
                }
                p
            }
            E::Bin(op, l, r) => {
                let mut x = self.expand(l, head)?;
                match op {
                    '+' | '-' => add(x, self.expand(r, head)?, if *op == '+' { 1 } else { -1 }),
                    '*' => self.reduce(mul(&x, &self.expand(r, head)?)?),
                    '/' => {
                        if let E::N(divisor) = r.as_ref() {
                            for v in x.values_mut() {
                                *v /= divisor
                            }
                            x
                        } else {
                            return Err(("PARSE_ERROR", "仅允许正整数分母".into()));
                        }
                    }
                    _ => return Err(("PARSE_ERROR", "运算符错误".into())),
                }
            }
            _ => return Err(("PARSE_ERROR", "当前仅支持多项式".into())),
        })
    }

    fn equal_indexed(&self, a: &E, b: &E, message: &str) -> R<()> {
        let check = |p: Poly, mut q: Poly| {
            if p == q {
                return true;
            }
            for v in q.values_mut() {
                *v = -std::mem::take(v)
            }
            p == q
        };
        if check(self.poly(a)?, self.poly(b)?) {
            return Ok(());
        }
        if !a.all(|t| !matches!(t, E::Product(..))) || !b.all(|t| !matches!(t, E::Product(..))) {
            if check(self.expand(a, true)?, self.expand(b, true)?) {
                return Ok(());
            }
        }
        let extended = |t: &E| !t.all(|v| !matches!(v, E::Cell(..) | E::Fold(..)));
        if extended(a) || extended(b) {
            for first in [false, true] {
                if check(
                    self.poly(&extract_edge(a, first))?,
                    self.poly(&extract_edge(b, first))?,
                ) {
                    return Ok(());
                }
            }
        }
        Err(("INVALID_STEP", message.into()))
    }

    fn indexed_equation(&self, s: &str, scope: Option<Family>) -> R<(E, E)> {
        syntax(!s.contains('@'), "保留符号 @")?;
        let sign = rx!(
            r"\\(?:operatorname\{sgn\}|sgn)\s*\(\s*(-?)\s*([A-Za-z]_(?:\{[a-z01](?:[+-]1)?\}|[a-z01]))\s*\)"
        );
        let normalized = sign.replace_all(s, |c: &regex::Captures| {
            if &c[1] == "-" {
                format!("(-@{})", &c[2])
            } else {
                format!("@{}", &c[2])
            }
        });
        // 求和与连乘上下限中的等号不计入方程等号。
        let mut eq = rx!(r"\\(?:sum|prod)_\{[a-z]=|=")
            .find_iter(&normalized)
            .filter(|m| m.as_str() == "=");
        let split = eq
            .next()
            .ok_or(("PARSE_ERROR", "要求唯一的方程等号".into()))?;
        syntax(eq.next().is_none(), "要求唯一的方程等号")?;
        let a = self.parse_indexed(&normalized[..split.start()], scope, "i")?;
        let b = self.parse_indexed(&normalized[split.end()..], scope, "i")?;
        require(
            self.indexed_dim(&a)? == self.indexed_dim(&b)? || literal_zero(&a) || literal_zero(&b),
            "两侧量纲不一致",
        )?;
        Ok((a, b))
    }

    fn indexed_target(&self, rule: &str, m: &Meta, scope: Option<Family>) -> R<E> {
        let from = get(m, "from");
        match rule {
            "ADD" | "SUB" => {
                let refs: Vec<_> = from.split(',').collect();
                syntax(refs.len() >= 2, "至少需要两条依据")?;
                let part = |label: &str| -> R<E> {
                    let (x, y, src) = self.lookup(label)?;
                    syntax(src == scope, "方程族范围不一致")?;
                    Ok(bin('-', x, y))
                };
                // 平衡表达式树，避免依据数量决定递归深度。SUB 等价于首项减去其余项之和。
                fn sum(labels: &[&str], part: &impl Fn(&str) -> R<E>) -> R<E> {
                    if labels.len() == 1 {
                        return part(labels[0]);
                    }
                    let (l, r) = labels.split_at(labels.len() / 2);
                    Ok(bin('+', sum(l, part)?, sum(r, part)?))
                }
                let target = if rule == "ADD" {
                    sum(&refs, &part)?
                } else {
                    bin('-', part(refs[0])?, sum(&refs[1..], &part)?)
                };
                self.indexed_dim(&target)?;
                Ok(target)
            }
            "PROD" => {
                let (x, y, src) = self.lookup(from)?;
                let span = src.ok_or(("PARSE_ERROR", "连乘需要方程族".into()))?;
                let target = bin(
                    '-',
                    aggregate(true, 'i', family_span(span), x),
                    aggregate(true, 'i', family_span(span), y),
                );
                self.indexed_dim(&target)?;
                Ok(target)
            }
            "SUM" => {
                let (x, y, src) = self.lookup(from)?;
                let span = src.ok_or(("PARSE_ERROR", "求和需要方程族".into()))?;
                let target = aggregate(false, 'i', family_span(span), bin('-', x, y));
                self.indexed_dim(&target)?;
                Ok(target)
            }
            "AT" => {
                let (x, y, src) = self.lookup(from)?;
                let (lo, hi, size) =
                    src.ok_or(("PARSE_ERROR", "仅支持取 0、1 或方程族的规模参数".into()))?;
                let (base, off, valid) = match get(m, "at") {
                    "0" => ('n', 0, lo == 0),
                    "1" => ('n', 1, lo <= 1 && hi == 0),
                    s if s == size.to_string() => (size, 0, lo <= 1 && hi == 0),
                    _ => return Err(("PARSE_ERROR", "仅支持取 0、1 或方程族的规模参数".into())),
                };
                require(valid, "端点超出方程族范围")?;
                Ok(endpoint(
                    &bin('-', x, y),
                    if get(m, "at") == "0" || get(m, "at") == "1" {
                        char::from(b'0' + off as u8)
                    } else {
                        base
                    },
                ))
            }
            _ if !from.is_empty() => {
                let (x, y, src) = self.lookup(from)?;
                syntax(src == scope, "不能变更方程族范围")?;
                Ok(bin('-', x, y))
            }
            _ => Ok(n(0)),
        }
    }

    pub(super) fn step_index(&mut self, m: &Meta, s: &str, base: bool) -> R<()> {
        let rule = get(m, "rule");
        let allowed = match rule {
            "PARAM" => "",
            "ARRAY" => "dim start kind shape",
            "AXIOM" => "range",
            "ALGEBRA" | "ADD" | "SUB" => "range from",
            "SUBST" => "range from using direction",
            "SUM" | "PROD" => "from",
            "AT" => "from at",
            "CHAIN" => "range from end",
            _ => return Err(("PARSE_ERROR", "符号模式不支持该规则或参数".into())),
        };
        syntax(
            m.keys().all(|k| {
                matches!(k.as_str(), "id" | "rule") || allowed.split_whitespace().any(|x| x == k)
            }),
            "符号模式不支持该规则或参数",
        )?;
        syntax(
            base == matches!(rule, "PARAM" | "ARRAY" | "AXIOM"),
            "规则所在文件不正确",
        )?;
        if rule == "PARAM" {
            syntax(
                self.arrays.is_empty() && self.symbols.values().all(|v| v.1 == "parameter"),
                "PARAM 必须在其他声明前",
            )?;
            for name in s.split(',').map(str::trim) {
                syntax(
                    rx!(r"^[a-hj-z]$").is_match(name) && !self.symbols.contains_key(name),
                    "规模参数必须为不重复的小写字母，保留 i",
                )?;
                self.symbols
                    .insert(name.into(), (ZERO, "parameter".into(), ZERO));
            }
            return Ok(());
        }
        if rule == "ARRAY" {
            syntax(
                rx!(r"^[a-zA-Z]$").is_match(s)
                    && s != "i"
                    && !self.symbols.contains_key(s)
                    && !self.arrays.contains_key(s)
                    && m.contains_key("dim"),
                "名字重复、缺少量纲或名称非法",
            )?;
            let dim = dimension(get(m, "dim"))?;
            let kind = get(m, "kind");
            let start = get(m, "start");
            syntax(
                matches!(start, "0" | "1") && matches!(kind, "" | "real" | "descending_binary"),
                "序列需要 start=0 或 1，可选 kind=descending_binary",
            )?;
            if let Some(shape) = m.get("shape") {
                syntax(
                    rx!(r"^[a-z](,[a-z])?$").is_match(shape) && kind != "descending_binary",
                    "shape 应为一个或两个规模参数，仅用于普通数组",
                )?;
                let axes: Vec<_> = shape.chars().filter(|&c| c != ',').collect();
                syntax(
                    axes.iter().all(|c| self.parameter(*c)),
                    "shape 引用了未声明的规模",
                )?;
                if axes != ['k'] {
                    self.shapes.insert(s.into(), axes);
                }
            } else {
                syntax(self.parameter('k'), "没有参数 k 时 ARRAY 必须指定 shape")?;
            }
            if kind == "descending_binary" {
                syntax(dim == ZERO, "二值序列必须无量纲")?;
                self.descending.insert(s.into());
            }
            self.arrays.insert(s.into(), (dim, i32::from(start == "1")));
            return Ok(());
        }
        let scope = bounds(get(m, "range"));
        syntax(
            !m.contains_key("range") || scope.map_or(false, |v| self.parameter(v.2)),
            "指标范围非法",
        )?;
        let (a, b) = self.indexed_equation(s, scope)?;
        match rule {
            "AXIOM" => {}
            "SUBST" => {
                let (l, r, src) = self.lookup(get(m, "from"))?;
                let (mut x, mut y, span) = self.lookup(get(m, "using"))?;
                let direction = get(m, "direction");
                syntax(
                    src == scope && matches!(direction, "" | "lr" | "rl"),
                    "代入范围或方向错误",
                )?;
                if direction == "rl" {
                    std::mem::swap(&mut x, &mut y)
                }
                syntax(
                    span.is_none() || scope.is_none() || span == scope,
                    "方程族代入必须在相同指标区间内进行",
                )?;
                let mut hit = false;
                let left = substitute(&l, scope, &x, &y, span, &mut hit);
                let right = substitute(&r, scope, &x, &y, span, &mut hit);
                require(hit && left == a && right == b, "代入结构或次数不符")?;
            }
            "CHAIN" => {
                // 末端 G(k)=0，再检查相邻残差 G(i-1)-G(i)。k=1 时仅需末端。
                let (x, y, src) = self.lookup(get(m, "from"))?;
                let (u, v, end) = self.lookup(get(m, "end"))?;
                syntax(
                    scope == Some(FULL)
                        && matches!(src, Some(FULL) | Some((2, 0, 'k')))
                        && end.is_none(),
                    "CHAIN 需要 1..k 的结论、相邻方程族和无自由指标的末端式",
                )?;
                syntax(
                    [&a, &b]
                        .iter()
                        .all(|t| t.all(|x| !matches!(x, E::Index(_) | E::Cell(..) | E::Fold(..)))),
                    "CHAIN 仅支持固定范围一维递推",
                )?;
                let residual = bin('-', a.clone(), b.clone());
                self.equal_indexed(&shift(&residual, 'k', 0), &bin('-', u, v), "末端条件不成立")?;
                let delta = bin('-', shift(&residual, 'i', -1), residual);
                self.equal_indexed(&delta, &bin('-', x, y), "相邻残差不成立")?;
            }
            _ => {
                let target = self.indexed_target(rule, m, scope)?;
                if rule == "PROD" {
                    let actual = if literal_zero(&a) { &b } else { &a };
                    require(
                        self.indexed_dim(actual)? == self.indexed_dim(&target)?,
                        "连乘结果的符号量纲与方程族不一致",
                    )?;
                }
                let residual = bin('-', a.clone(), b.clone());
                self.equal_indexed(
                    &residual,
                    &target,
                    "符号残差不一致，请核对下标、边界项与系数",
                )?;
            }
        }
        self.eqs.insert(get(m, "id").into(), (a, b, scope));
        Ok(())
    }
}

fn substitute(
    t: &E,
    bound: Option<Family>,
    x: &E,
    y: &E,
    span: Option<Family>,
    hit: &mut bool,
) -> E {
    fn walk(
        t: &E,
        bound: Option<Family>,
        pair: (&E, &E),
        original: (&E, &E),
        span: Option<Family>,
        hit: &mut bool,
    ) -> E {
        if let Some((bounds, id)) = binding(t) {
            if span.is_some() {
                let x = rename(original.0, 'i', id);
                let y = rename(original.1, 'i', id);
                return t.map_children(|body| {
                    walk(body, family(bounds), (&x, &y), original, span, hit)
                });
            }
        }
        if t == pair.0 && (span.is_none() || bound == span) {
            *hit = true;
            pair.1.clone()
        } else {
            t.map_children(|v| walk(v, bound, pair, original, span, hit))
        }
    }
    walk(t, bound, (x, y), (x, y), span, hit)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn kernel() -> Kernel {
        let mut k = Kernel::default();
        k.symbols
            .insert("k".into(), (ZERO, "parameter".into(), ZERO));
        k.arrays.insert("F".into(), (ZERO, 0));
        k
    }

    #[test]
    fn telescoping_and_empty_ranges() {
        let k = kernel();
        for s in [
            r"\sum_{i=1}^{k}((F_i-F_{i-1})/2)=(F_k-F_0)/2",
            r"\sum_{i=1}^{k-1}(F_i)=\sum_{j=2}^{k}(F_{j-1})",
            r"\sum_{i=2}^{k}(1)=k-1",
        ] {
            let (a, b) = k.indexed_equation(s, None).unwrap();
            assert_eq!(k.poly(&a).unwrap(), k.poly(&b).unwrap(), "{s}");
        }
        let (a, b) = k
            .indexed_equation(r"\sum_{j=1}^{k}(F_j)=\sum_{j=1}^{k-1}(F_j)", None)
            .unwrap();
        assert_ne!(k.poly(&a).unwrap(), k.poly(&b).unwrap());
    }

    #[test]
    fn index_binding_and_endpoints() {
        let k = kernel();
        for s in [
            r"\sum_{i=1}^k(F_j)",
            r"\sum_{i=2}^{k-1}(F_i)",
            r"\sum_{i=1}^k(F_i)+F_i",
            "F_{k+1}",
        ] {
            assert!(k.parse_indexed(s, None, "i").is_err(), "{s}");
        }
        assert!(k.parse_indexed("F_{i-1}", Some((0, 0, 'k')), "i").is_err());
        assert!(k.parse_indexed("F_{i-1}", Some(FULL), "i").is_ok());
    }
}
