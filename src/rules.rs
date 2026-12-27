//! 普通模式规则。结构替换在原始表达式树上执行，代数比较才代入分支状态。
use super::*;

fn option<'a>(m: &'a Meta, key: &str, default: &'a str) -> &'a str {
    m.get(key).map(String::as_str).unwrap_or(default)
}

// 顺序替换可能在很少几步内产生指数规模的中间树。
// 在复制新节点前检查预算，且不再进入本轮已替换的子树搜索模式。
fn replace(
    a: &E,
    table: &mut Map<&E, (&E, usize)>,
    occurrence: Option<usize>,
    budget: &mut usize,
    depth: usize,
    search: bool,
) -> R<E> {
    if depth > 128 || *budget == 0 {
        return Err(("RESOURCE_LIMIT", "替换后的表达式过大或过深".into()));
    }
    if search {
        if let Some((target, count)) = table.get_mut(a) {
            *count += 1;
            if occurrence.is_none() || occurrence == Some(*count) {
                let t = *target;
                return replace(t, table, occurrence, budget, depth, false);
            }
        }
    }
    *budget -= 1;
    let mut child = |x: &E| replace(x, table, occurrence, budget, depth + 1, search);
    Ok(match a {
        E::Bin(op, x, y) => bin(*op, child(x)?, child(y)?),
        E::Pow(x, k) => E::Pow(Box::new(child(x)?), *k),
        E::F(name, x) => E::F(name.clone(), Box::new(child(x)?)),
        _ => a.clone(),
    })
}

impl Kernel {
    fn diff(&self, a: &E, var: &E) -> R<E> {
        match a {
            E::N(_) => Ok(n(0)),
            E::V(_) if a == var => Ok(n(1)),
            E::V(x) => match self.symbols[x].1.as_str() {
                "const" | "independent" => Ok(n(0)),
                _ => Err(("MISSING_CONDITION", format!("{x} 对求导变量的依赖未知"))),
            },
            E::F(name, x) => {
                let outer = match name.as_str() {
                    r"\sin" => E::F(r"\cos".into(), x.clone()),
                    r"\cos" => bin('*', n(-1), E::F(r"\sin".into(), x.clone())),
                    r"\exp" => a.clone(),
                    _ => return Err(("UNSUPPORTED", "未支持自定义函数的导数".into())),
                };
                Ok(bin('*', outer, self.diff(x, var)?))
            }
            E::Pow(x, k) => {
                let dx = self.diff(x, var)?;
                if *k == 0 {
                    return Ok(n(0));
                }
                Ok(bin(
                    '*',
                    bin('*', n(*k as i32), E::Pow(x.clone(), k - 1)),
                    dx,
                ))
            }
            E::Bin(op, x, y) => {
                let dx = self.diff(x, var)?;
                let dy = self.diff(y, var)?;
                if matches!(op, '+' | '-') {
                    return Ok(bin(*op, dx, dy));
                }
                let p = bin('*', dx, *y.clone());
                let q = bin('*', *x.clone(), dy);
                if *op == '*' {
                    Ok(bin('+', p, q))
                } else {
                    Ok(bin('/', bin('-', p, q), E::Pow(y.clone(), 2)))
                }
            }
            _ => Err(("UNSUPPORTED", "不支持该表达式的导数".into())),
        }
    }
    fn check_diff(&self, s: &str) -> R<()> {
        let c = rx!(r"^\\frac\{\\mathrm\{d\}\}\{\\mathrm\{d\}([a-zA-Z])\}\s*\((.+)\)\s*=(.+)$")
            .captures(s)
            .ok_or_else(|| {
                (
                    "PARSE_ERROR",
                    r"要求 \frac{\mathrm{d}}{\mathrm{d}x}(表达式)=导数".into(),
                )
            })?;
        let (v, a, b) = (self.parse(&c[1])?, self.parse(&c[2])?, self.parse(&c[3])?);
        syntax(
            matches!(&v,E::V(x) if self.symbols[x].1=="independent"),
            "求导变量须声明为独立变量",
        )?;
        require(
            combine(self.dim(&a, None)?, self.dim(&v, None)?, -1)? == self.dim(&b, None)?
                || b == n(0),
            "导数量纲错误",
        )?;
        require(same(&self.diff(&a, &v)?, &b)?, "导数不一致")
    }
    fn declare(&mut self, m: &Meta, s: &str) -> R<()> {
        let name = clean(s);
        let kind = option(m, "kind", "var");
        syntax(rx!(&format!("^{NAME}$")).is_match(s) &&
               rx!(r"^(?:[a-zA-Z]|\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|theta|rho|mu|nu|xi|eta|lambda|sigma|omega|phi|tau|Delta|Omega|Phi|pi))(?:_[a-zA-Z0-9]+)?$").is_match(&name)
               && !self.symbols.contains_key(&name),format!("符号重复或无效 {s}"))?;
        syntax(
            matches!(
                kind,
                "var" | "func" | "independent" | "const" | "derived" | "binary"
            ) && m.contains_key("dim")
                && m.contains_key("arg") == (kind == "func"),
            "声明需要量纲，函数还需要参数量纲",
        )?;
        syntax(kind != "binary" || m["dim"] == "1", "二值量必须无量纲")?;
        self.symbols.insert(
            name,
            (
                dimension(&m["dim"])?,
                kind.into(),
                dimension(option(m, "arg", "1"))?,
            ),
        );
        Ok(())
    }
    fn check_algebra(&self, m: &Meta, a: &E, b: &E) -> R<()> {
        let (p, q) = match get(m, "rule") {
            "MUL" | "DIV" => {
                syntax(
                    m.contains_key("from") && m.contains_key("factor"),
                    "同乘同除需要 from 和 factor",
                )?;
                let (l, r, _) = self.lookup(&m["from"])?;
                let factor = self.parse(&m["factor"])?;
                self.dim(&factor, None)?;
                if !self.nz(&factor)? {
                    return Err(("MISSING_CONDITION", "同乘同除需要已证非零的因子".into()));
                }
                let op = if m["rule"] == "MUL" { '*' } else { '/' };
                let left = bin(op, l, factor.clone());
                let right = bin(op, r, factor);
                self.dim(&left, None)?;
                self.dim(&right, None)?;
                (left, right)
            }
            "ADD" | "SUB" => {
                let refs: Vec<_> = get(m, "from").split(',').collect();
                syntax(refs.len() >= 2, "方程加减至少需要两个依据")?;
                if refs.len() > 128 {
                    return Err(("RESOURCE_LIMIT", "方程加减依据过多".into()));
                }
                let op = if m["rule"] == "ADD" { '+' } else { '-' };
                let (mut l, mut r, _) = self.lookup(refs[0])?;
                for label in &refs[1..] {
                    let (x, y, _) = self.lookup(label)?;
                    l = bin(op, l, x);
                    r = bin(op, r, y);
                    self.dim(&l, None)?;
                    self.dim(&r, None)?;
                }
                (l, r)
            }
            _ if m.contains_key("from") => {
                let (l, r, _) = self.lookup(&m["from"])?;
                (l, r)
            }
            _ => (n(0), n(0)),
        };
        let residual = bin('-', self.specialize(a), self.specialize(b));
        let (x, y) = (self.specialize(&p), self.specialize(&q));
        let expected = bin('-', x.clone(), y.clone());
        if same(&residual, &expected)? || same(&residual, &bin('-', y, x))? {
            return Ok(());
        }
        let mut message = "等式两侧之差与依据不一致".to_string();
        if let Some(diff) = difference(&residual, &expected) {
            message.push_str(&format!("，通分后残差分子（提交式减正向依据）为 {diff}"));
        }
        Err(("INVALID_STEP", message))
    }
    fn check_subst(&self, m: &Meta, a: &E, b: &E) -> R<()> {
        syntax(
            m.contains_key("from") && m.contains_key("using"),
            "替换需要 from 和 using",
        )?;
        let (mut left, mut right, _) = self.lookup(&m["from"])?;
        let direction = option(m, "direction", "lr");
        let mode = option(m, "mode", "simultaneous");
        let occ = option(m, "occurrence", "all");
        syntax(
            matches!(direction, "lr" | "rl")
                && matches!(mode, "simultaneous" | "sequential")
                && (occ == "all" || rx!(r"^[1-9][0-9]*$").is_match(occ)),
            "替换参数错误",
        )?;
        let occurrence = if occ == "all" {
            None
        } else {
            Some(
                occ.parse::<usize>()
                    .map_err(|_| ("RESOURCE_LIMIT", "位置编号过大".to_owned()))?,
            )
        };
        let labels = if m.contains_key("index") {
            branches::expand_index(m)?
        } else {
            m["using"].split(',').map(String::from).collect()
        };
        let mut pairs = Vec::new();
        for label in labels {
            let (x, y, _) = self.lookup(&label)?;
            pairs.push(if direction == "lr" { (x, y) } else { (y, x) });
        }
        syntax(
            !pairs.is_empty() && (occurrence.is_none() || pairs.len() == 1),
            "指定位置仅适用于单条依据",
        )?;
        let width = if mode == "simultaneous" {
            pairs.len()
        } else {
            1
        };
        for group in pairs.chunks(width) {
            let mut table: Map<_, _> = group.iter().map(|(x, y)| (x, (y, 0usize))).collect();
            require(
                table.len() == group.len()
                    && table.keys().all(|&pattern| {
                        pattern.all(|t| std::ptr::eq(t, pattern) || !table.contains_key(t))
                    }),
                "同时替换的模式重复或嵌套",
            )?;
            let mut budget = 50_000;
            left = replace(&left, &mut table, occurrence, &mut budget, 0, true)?;
            right = replace(&right, &mut table, occurrence, &mut budget, 0, true)?;
            require(
                table
                    .values()
                    .all(|(_, count)| *count >= occurrence.unwrap_or(1)),
                "未找到指定的替换结构或位置",
            )?;
            self.dim(&left, None)?;
            self.dim(&right, None)?;
        }
        require(
            &left == a && &right == b,
            "替换结果不匹配，请检查遗漏、方向或额外化简",
        )
    }
    fn check_truncate(&self, m: &Meta, a: &E, b: &E, order: &str, vars: &str) -> R<()> {
        let order = order
            .parse::<usize>()
            .map_err(|_| ("RESOURCE_LIMIT", "截断阶数过大".to_owned()))?;
        let mut vs = Set::new();
        for name in vars.split(',') {
            let v = self.parse(name)?;
            syntax(
                order > 0 && matches!(v, E::V(_)) && vs.insert(v),
                "截断变量或阶数错误",
            )?;
        }
        let before = if let Some(label) = m.get("from") {
            let (p, q, _) = self.lookup(label)?;
            require(&p == a, "截断前后左侧必须相同")?;
            q
        } else {
            a.clone()
        };
        for x in [&before, b] {
            if !x.all(|t| {
                matches!(
                    t,
                    E::V(_) | E::N(_) | E::Bin('+' | '-' | '*', _, _) | E::Pow(_, _)
                )
            }) {
                return Err(("UNSUPPORTED", "形式截断仅支持多项式".into()));
            }
        }
        let mut low = rational(&before)?.0;
        low.retain(|term, _| term.iter().filter(|t| vs.contains(*t)).count() < order);
        require(low == rational(b)?.0, "低阶系数错误或仍保留待截断项")
    }
    pub(super) fn step(&mut self, m: &Meta, s: &str, base: bool) -> R<()> {
        let rule = get(m, "rule");
        let fields = match rule {
            "MUL" | "DIV" => "from factor",
            "BOUND" => "from",
            "ORDER" | "NONZERO" | "AXIOM" | "DEFINE" | "DIFF" => "",
            "ADD" | "SUB" | "ALGEBRA" | "TRUNCATE" => "from",
            "DECLARE" => "dim kind arg",
            "SUBST" => "from using direction occurrence mode index",
            _ => return Err(("UNSUPPORTED", format!("未支持规则 {rule}"))),
        };
        syntax(
            m.keys().all(|key| {
                matches!(key.as_str(), "id" | "rule") || fields.split_whitespace().any(|f| f == key)
            }),
            "未知指令参数",
        )?;
        syntax(
            base == matches!(rule, "DECLARE" | "NONZERO" | "AXIOM" | "ORDER"),
            "全局条件只能写在条件文件，推导只能写在推导文件",
        )?;
        match rule {
            "ORDER" => {
                return syntax(
                    branches::order_names(s)?
                        .iter()
                        .all(|x| self.symbols.contains_key(x) && self.binary.contains(x)),
                    "请先声明二值量",
                )
            }
            "DECLARE" => return self.declare(m, s),
            "NONZERO" => {
                let end = rx!(r"\\neq?\s*0\s*$")
                    .find(s)
                    .ok_or_else(|| ("PARSE_ERROR", r"应写为表达式 \ne 0".into()))?;
                let a = self.parse(&s[..end.start()])?;
                self.dim(&a, None)?;
                require(
                    !self.forced_zero(&a) && !same(&a, &n(0))?,
                    "恒为零的表达式不能声明非零",
                )?;
                self.nonzero.insert(a);
                return Ok(());
            }
            "BOUND" => return self.bound(s, m.get("from")),
            "DIFF" => return self.check_diff(s),
            _ => (),
        }
        let (a, b, trunc) = if rule == "TRUNCATE" {
            let c = rx!(
                r"^(.+?)\\overset\{\\operatorname\{drop\}_\{\\ge\s*(\d+)\}\(([^)]+)\)\}\{=\}(.+)$"
            )
            .captures(s)
            .ok_or_else(|| {
                (
                    "PARSE_ERROR",
                    r"截断等号格式为 \overset{\operatorname{drop}_{\ge 2}(h)}{=}".into(),
                )
            })?;
            (self.parse(&c[1])?, self.parse(&c[4])?, Some(c))
        } else {
            let sep = if rule == "DEFINE" {
                r"\overset{\mathrm{def}}{=}"
            } else {
                "="
            };
            syntax(s.matches(sep).count() == 1, "需要唯一的对应等号")?;
            let (left, right) = s.split_once(sep).unwrap();
            (self.parse(left)?, self.parse(right)?, None)
        };
        let fresh = if rule == "DEFINE" {
            match &a {
                E::V(x) if self.symbols[x].1 == "derived" && !self.defined.contains(x) => {
                    Some(x.as_str())
                }
                _ => {
                    return Err((
                        "INVALID_STEP",
                        "定义左侧必须是尚未定义的 derived 符号".into(),
                    ))
                }
            }
        } else {
            None
        };
        require(
            self.dim(&a, fresh)? == self.dim(&b, None)? || literal_zero(&a) || literal_zero(&b),
            "等号两侧量纲不一致",
        )?;
        if let Some(x) = fresh {
            self.defined.insert(x.into());
        }
        if let Some(c) = trunc {
            return self.check_truncate(m, &a, &b, &c[2], &c[3]);
        }
        match rule {
            "ALGEBRA" | "ADD" | "SUB" | "MUL" | "DIV" => self.check_algebra(m, &a, &b)?,
            "SUBST" => self.check_subst(m, &a, &b)?,
            _ => (),
        }
        // 仅对精确等式两边的完整表达式传递非零性。
        if self.nz(&a)? || self.nz(&b)? {
            self.nonzero.extend([a.clone(), b.clone()]);
        }
        self.eqs.insert(m["id"].clone(), (a, b, None));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: &str, rule: &str, s: &str) -> String {
        format!("<!-- fcheck: id={id} rule={rule} -->\n$$\n{s}\n$$\n")
    }

    fn declared() -> String {
        block("X", "DECLARE kind=independent dim=1", "x")
            + &block("Y", "DECLARE dim=1", "y")
            + &block("Z", "DECLARE dim=1", "z")
    }

    fn status(c: &str, p: &str, expected: &str) {
        let r = check(c, p);
        assert_eq!(r["status"], expected, "{}", r["first_error"]);
    }

    #[test]
    fn exact_rationals_and_dimensions() {
        let c = block("L", "DECLARE dim=L", "l");
        for (s, expected) in [
            ("l/3+l/6=l/2", "VERIFIED"),
            ("9007199254740993=9007199254740992", "INVALID_STEP"),
            ("l/l=1", "MISSING_CONDITION"),
            ("l^0=1", "MISSING_CONDITION"),
            ("l+1=l+1", "INVALID_STEP"),
            ("l=0*l+l", "VERIFIED"),
        ] {
            status(&c, &block("Q", "ALGEBRA", s), expected)
        }
        let c = c + &block("N", "NONZERO", r"l\ne 0");
        status(&c, &block("Q", "ALGEBRA", "l/l=l^0"), "VERIFIED")
    }

    #[test]
    fn fresh_definitions() {
        let c = declared() + &block("D", "DECLARE kind=derived dim=1", "u");
        let d = block("A", "DEFINE", r"u\overset{\mathrm{def}}{=}x+1");
        status(&c, &block("Q", "ALGEBRA", "u=u"), "INVALID_STEP");
        status(
            &c,
            &block("A", "DEFINE", r"u\overset{\mathrm{def}}{=}u+1"),
            "INVALID_STEP",
        );
        status(
            &c,
            &(d.clone() + &block("Q", "ALGEBRA from=A", "x=u-1")),
            "VERIFIED",
        );
        status(
            &c,
            &(d + &block("B", "DEFINE", r"u\overset{\mathrm{def}}{=}x+1")),
            "INVALID_STEP",
        );
    }

    #[test]
    fn replacement_order_and_structure() {
        let c = declared()
            + &block("A", "AXIOM", "x=y+x")
            + &block("B", "AXIOM", "x=y")
            + &block("C", "AXIOM", "y=z")
            + &block("D", "AXIOM", "y+x=z");
        for (args, s, expected) in [
            ("using=B,C", "y=z+y", "VERIFIED"),
            ("using=B,C mode=sequential", "z=z+z", "VERIFIED"),
            ("using=B occurrence=2", "x=y+y", "VERIFIED"),
            ("using=B occurrence=3", "x=y+y", "INVALID_STEP"),
            ("using=B", "y=2*y", "INVALID_STEP"),
            ("using=B,D", "y=z", "INVALID_STEP"),
            ("using=B direction=rl", "x=x+x", "VERIFIED"),
        ] {
            status(
                &c,
                &block("Q", &format!("SUBST from=A {args}"), s),
                expected,
            )
        }
    }

    #[test]
    fn derivative_and_truncation_are_not_facts() {
        let c = declared() + &block("N", "NONZERO", r"x\ne 0");
        let d = block(
            "D",
            "DIFF",
            r"\frac{\mathrm{d}}{\mathrm{d}x}(\cos(x)/x)=(-x*\sin(x)-\cos(x))/x^2",
        );
        let t = block(
            "T",
            "TRUNCATE",
            r"(1+x)*(1+y)\overset{\operatorname{drop}_{\ge 2}(x,y)}{=}1+x+y",
        );
        for (id, p) in [("D", d), ("T", t)] {
            status(&c, &p, "VERIFIED");
            status(
                &c,
                &(p + &block("Q", &format!("ALGEBRA from={id}"), "x=x")),
                "INVALID_STEP",
            )
        }
        status(
            &c,
            &block("D", "DIFF", r"\frac{\mathrm{d}}{\mathrm{d}x}(y)=0"),
            "MISSING_CONDITION",
        )
    }

    #[test]
    fn replacement_growth_is_bounded() {
        let c = declared() + &block("A", "AXIOM", "x=y") + &block("B", "AXIOM", "x=x+x");
        let labels = vec!["B"; 20].join(",");
        status(
            &c,
            &block(
                "Q",
                &format!("SUBST from=A using={labels} mode=sequential"),
                "x=y",
            ),
            "RESOURCE_LIMIT",
        );
    }
}
