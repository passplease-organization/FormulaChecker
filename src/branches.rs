//! 有限工况按需展开。局部结论和全局结论都只记录自身涉及的变量。
use super::*;

type Names = Set<String>;

pub(super) fn order_names(s: &str) -> R<Vec<String>> {
    let seq: Vec<_> = rx!(r"\\geq?|>=")
        .split(s)
        .map(|x| clean(x.trim()))
        .collect();
    syntax(
        seq.len() > 1 && seq.iter().collect::<Set<_>>().len() == seq.len(),
        "ORDER 需要不同二值变量组成的降序链",
    )?;
    Ok(seq)
}

pub(super) fn expand_index(m: &Meta) -> R<Vec<String>> {
    let error = ("PARSE_ERROR", "指标范围错误".to_owned());
    let span = rx!(r"^([a-zA-Z]):([0-9]+)\.\.([0-9]+)$")
        .captures(get(m, "index"))
        .ok_or_else(|| error.clone())?;
    let first = span[2].parse::<u64>().map_err(|_| error.clone())?;
    let last = span[3].parse::<u64>().map_err(|_| error)?;
    syntax(first <= last && last - first < 1000, "指标范围错误")?;
    let label = get(m, "using");
    syntax(
        !label.contains(',') && label.ends_with(&format!("_{}", &span[1])),
        "有限批量替换要求 using=A_i index=i:1..3",
    )?;
    Ok((first..=last)
        .map(|i| format!("{}{i}", &label[..label.len() - 1]))
        .collect())
}

fn sign() -> &'static Regex {
    rx!(&format!(
        r"\\(?:operatorname\{{sgn\}}|sgn)\s*\(\s*(-?)\s*({NAME})\s*\)"
    ))
}

fn point(k: &Kernel, x: &str) -> bool {
    x.strip_suffix("_i").map_or(false, |a| {
        k.arrays.contains_key(a) && !k.shapes.contains_key(a)
    })
}

fn is_axis(k: &Kernel, x: &str) -> bool {
    point(k, x)
        || matches!(
            k.symbols.get(x).map(|a| a.1.as_str()),
            Some("var" | "independent" | "const" | "binary" | "enum")
        )
}

fn variable(k: &Kernel, x: &str) -> R<i32> {
    syntax(is_axis(k, x), format!("分支变量必须是已声明的基础量 {x}"))?;
    k.state
        .get(x)
        .copied()
        .ok_or_else(|| ("PARSE_ERROR", format!("未展开分支变量 {x}")))
}

struct Guard<'a> {
    name: String,
    op: &'a str,
    rhs: i32,
}
impl Guard<'_> {
    fn matches(&self, k: &Kernel) -> R<bool> {
        let v = variable(k, &self.name)?;
        let b = self.rhs;
        syntax(
            b == 0 || k.binary.contains(&self.name),
            "连续量仅支持与零比较",
        )?;
        Ok(match self.op {
            "=" => v == b,
            r"\ne" | r"\neq" => v != b,
            "<" => v < b,
            ">" => v > b,
            ">=" | r"\ge" | r"\geq" => v >= b,
            "<=" | r"\le" | r"\leq" => v <= b,
            _ => unreachable!(),
        })
    }
}

struct Cases<'a> {
    span: std::ops::Range<usize>,
    lines: Vec<(&'a str, Vec<Guard<'a>>)>,
}

impl<'a> Cases<'a> {
    fn parse(s: &'a str, own: &mut Names) -> R<Option<Self>> {
        let mut cases = rx!(r"\\begin\{cases\}(.*?)\\end\{cases\}").captures_iter(s);
        let c = match cases.next() {
            None => return Ok(None),
            Some(c) => c,
        };
        syntax(cases.next().is_none(), "每条等式最多一个 cases")?;
        let mut lines = vec![];
        for line in rx!(BREAK).split(c.get(1).unwrap().as_str()) {
            let (value, condition) = line
                .split_once('&')
                .ok_or_else(|| ("PARSE_ERROR", "cases 每行需要表达式和条件".into()))?;
            syntax(!condition.contains('&'), "cases 每行需要表达式和条件")?;
            let value = value.trim();
            let value = value.strip_suffix(',').unwrap_or(value).trim();
            syntax(!value.is_empty(), "分支值为空")?;
            let mut guards = vec![];
            for part in rx!(r",|\\land\b").split(condition) {
                let g = rx!(&format!(
                    r"^({NAME})\s*(>=|<=|>|<|=|\\geq?|\\leq?|\\neq?)\s*([01])$"
                ))
                .captures(part.trim())
                .ok_or_else(|| {
                    (
                        "PARSE_ERROR",
                        format!("分支须用单个变量与零比较，二值量可与一比较。不支持 {part}"),
                    )
                })?;
                let name = clean(&g[1]);
                own.insert(name.clone());
                guards.push(Guard {
                    name,
                    op: g.get(2).unwrap().as_str(),
                    rhs: i32::from(&g[3] == "1"),
                });
            }
            lines.push((value, guards));
        }
        Ok(Some(Self {
            span: c.get(0).unwrap().range(),
            lines,
        }))
    }

    fn choose(&self, k: &Kernel, used: &mut Set<usize>) -> R<&str> {
        let mut hits = vec![];
        for (i, (_, terms)) in self.lines.iter().enumerate() {
            let mut hit = true;
            for term in terms {
                hit &= term.matches(k)?
            }
            if hit {
                hits.push(i + 1);
            }
        }
        require(!hits.is_empty(), "分段未覆盖当前工况")?;
        require(hits.len() == 1, format!("分段重叠，命中行 {hits:?}"))?;
        used.insert(hits[0]);
        Ok(self.lines[hits[0] - 1].0)
    }
}

fn select(
    s: &str,
    cases: Option<&Cases>,
    k: &Kernel,
    indexed: bool,
    used: &mut Set<usize>,
) -> R<String> {
    let mut formula = s.to_owned();
    if let Some(c) = cases {
        formula.replace_range(c.span.clone(), &format!("({})", c.choose(k, used)?));
    }
    let mut pos = 0;
    let mut out = String::new();
    for m in sign().captures_iter(&formula) {
        // 保留序列的局部符号函数，交由方程族内核按指标处理。
        if indexed && m[2].contains('_') {
            continue;
        }
        let v = variable(k, &clean(&m[2]))?.signum();
        let span = m.get(0).unwrap();
        out.push_str(&formula[pos..span.start()]);
        out.push_str(&format!("({})", if m[1].is_empty() { v } else { -v }));
        pos = span.end();
    }
    out.push_str(&formula[pos..]);
    Ok(out)
}

#[derive(Default)]
struct Domains {
    sizes: Map<String, i32>,
    orders: Set<(String, String)>,
    nz: Names,
    signs: Map<String, u8>,
    active: Names,
    cached: Option<(Names, Vec<State>)>,
}

impl Domains {
    fn values(&self, x: &str) -> std::ops::Range<i32> {
        match self.sizes.get(x) {
            Some(&size) => 0..size,
            None => -1..2,
        }
    }

    fn when(&self, s: &str) -> R<State> {
        let mut tests = State::new();
        for item in s.split(',') {
            let (x, v) = item.split_once(':').unwrap_or(("", ""));
            let x = clean(x);
            syntax(
                self.active.contains(&x)
                    && !tests.contains_key(&x)
                    && rx!(r"^-?[0-9]+$").is_match(v),
                "when 需要已展开的变量和状态编号，例如 Q:1",
            )?;
            let v = v
                .parse()
                .map_err(|_| ("PARSE_ERROR", "状态编号越界".into()))?;
            syntax(self.values(&x).contains(&v), "状态编号越界")?;
            tests.insert(x, v);
        }
        Ok(tests)
    }

    fn describe(&self, w: &State) -> String {
        w.iter()
            .map(|(x, &v)| {
                if self.sizes.contains_key(x) || v == 0 {
                    format!("{x}={v}")
                } else if v < 0 {
                    format!("{x}<0")
                } else {
                    format!("{x}>0")
                }
            })
            .collect::<Vec<_>>()
            .join("，")
    }

    fn enumerate(&self) -> R<Vec<State>> {
        let mut states = vec![State::new()];
        for x in &self.active {
            let mut next = vec![];
            for w in states {
                for v in self.values(x) {
                    if (v == 0 && self.nz.contains(x))
                        || self
                            .signs
                            .get(x)
                            .map_or(false, |mask| !signs::allowed(*mask, v))
                    {
                        continue;
                    }
                    if self.orders.iter().any(|(a, b)| {
                        (x == a && w.get(b).map_or(false, |&n| v < n))
                            || (x == b && w.get(a).map_or(false, |&n| v > n))
                    }) {
                        continue;
                    }
                    if next.len() >= 4096 {
                        return Err(("RESOURCE_LIMIT", "工况超过 4096".into()));
                    }
                    let mut trial = w.clone();
                    trial.insert(x.clone(), v);
                    next.push(trial);
                }
            }
            if next.is_empty() {
                return Err(("RESOURCE_LIMIT", "工况为空".into()));
            }
            states = next;
        }
        Ok(states)
    }

    fn refresh(&mut self) -> R<()> {
        if !self
            .cached
            .as_ref()
            .map_or(false, |(a, _)| a == &self.active)
        {
            self.cached = Some((self.active.clone(), self.enumerate()?));
        }
        Ok(())
    }

    fn states(&self) -> &[State] {
        &self.cached.as_ref().unwrap().1
    }

    fn declare(
        &mut self,
        k: &mut Kernel,
        m: &mut Meta,
        s: &str,
        base: bool,
        indexed: bool,
    ) -> R<()> {
        self.cached = None;
        let name = clean(s);
        match get(m, "rule") {
            "PARAM" | "ARRAY" => {
                k.step_index(m, s, base)?;
                if k.descending.contains(s) {
                    self.sizes.insert(format!("{s}_i"), 2);
                }
            }
            "DECLARE" => {
                syntax(
                    !indexed
                        || (rx!(r"^[A-Za-z]$").is_match(s)
                            && s != "i"
                            && !k.arrays.contains_key(s)
                            && matches!(
                                get(m, "kind"),
                                "" | "var" | "const" | "independent" | "binary" | "enum"
                            )),
                    "符号模式标量须为单字母，且不能与指标或序列重名",
                )?;
                if get(m, "kind") == "enum" {
                    let size = get(m, "size").parse().unwrap_or(0);
                    syntax(
                        rx!(r"^[0-9]+$").is_match(get(m, "size"))
                            && (2..=4096).contains(&size)
                            && get(m, "dim") == "1",
                        "工况编号需指定 size=2 至 4096 且无量纲",
                    )?;
                    m.remove("size");
                    m.insert("kind".into(), "binary".into());
                    k.step(m, s, base)?;
                    k.symbols.insert(name.clone(), (ZERO, "enum".into(), ZERO));
                    self.sizes.insert(name, size);
                } else {
                    k.step(m, s, base)?;
                    if get(m, "kind") == "binary" {
                        self.sizes.insert(name.clone(), 2);
                        k.binary.insert(name);
                    }
                }
            }
            "ORDER" => {
                k.step(m, s, base)?;
                for pair in order_names(s)?.windows(2) {
                    self.orders.insert((pair[0].clone(), pair[1].clone()));
                }
                // 部分合并隐藏中间变量后，仍保留顺序约束的传递闭包。
                for x in &k.binary {
                    let mut extra = vec![];
                    for (a, _) in self.orders.iter().filter(|(_, c)| c == x) {
                        for (_, b) in self.orders.iter().filter(|(d, _)| d == x) {
                            extra.push((a.clone(), b.clone()));
                        }
                    }
                    self.orders.extend(extra);
                }
            }
            "SIGN" => {
                syntax(
                    base && !indexed && m.len() == 2,
                    "SIGN 仅用于普通模式条件文件，无附加参数",
                )?;
                let (name, mask) = k.sign_condition(s)?;
                self.signs.insert(name, mask);
            }
            "NONZERO" => {
                syntax(
                    !indexed || rx!(r"^[A-Za-z]\s*\\neq?\s*0$").is_match(s),
                    "符号模式仅支持单一标量非零条件",
                )?;
                k.step(m, s, base)?;
                if let Some(c) = rx!(&format!(r"^({NAME})\s*\\neq?\s*0$")).captures(s) {
                    self.nz.insert(clean(&c[1]));
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

fn key(w: &State, scope: &Names) -> Vec<i32> {
    scope.iter().map(|x| w[x]).collect()
}

struct Fact {
    scope: Names,
    table: Map<Vec<i32>, Eqn>,
    local: bool,
}

fn dependencies(m: &Meta) -> R<Vec<String>> {
    if m.contains_key("index") {
        let mut refs = vec![get(m, "from").to_owned()];
        refs.extend(expand_index(m)?);
        return Ok(refs);
    }
    Ok(["from", "using", "end"]
        .iter()
        .filter_map(|&x| m.get(x))
        .flat_map(|s| s.split(','))
        .map(str::to_owned)
        .collect())
}

#[derive(Default)]
struct Dispatcher {
    indexed: bool,
    common: Kernel,
    domains: Domains,
    facts: Map<String, Fact>,
    peak: usize,
}

impl Dispatcher {
    fn apply(&mut self, input: Row, row: &mut Value) -> R<()> {
        let Row {
            base,
            line: _,
            mut m,
            s,
        } = input;
        let rule = get(&m, "rule").to_owned();
        let label = get(&m, "id").to_owned();
        let indexed = self.indexed;
        let common = &mut self.common;
        let domains = &mut self.domains;
        if matches!(rule.as_str(), "DECLARE" | "NONZERO" | "ORDER" | "SIGN")
            || indexed && matches!(rule.as_str(), "PARAM" | "ARRAY")
        {
            return domains.declare(common, &mut m, &s, base, indexed);
        }
        syntax(!base || rule == "AXIOM", "条件文件中只能声明前提")?;
        syntax(
            !indexed || !m.contains_key("index"),
            "符号模式请使用 range 指定方程族",
        )?;
        let mut own = Names::new();
        for c in sign().captures_iter(&s) {
            if !indexed || !c[2].contains('_') {
                own.insert(clean(&c[2]));
            }
        }
        let cases = Cases::parse(&s, &mut own)?;
        // 只屏蔽协议中的固定文本，保留函数实参、分支条件和各行表达式。
        let expressions = rx!(
            r"\\(?:begin\{cases\}|end\{cases\}|operatorname\{(?:sgn|drop)\}|mathrm\{(?:def|d)\})"
        )
        .replace_all(&s, " ");
        for t in token()
            .find_iter(&expressions)
            .chain(token().find_iter(get(&m, "factor")))
        {
            let x = clean(t.as_str());
            if matches!(
                common.symbols.get(&x).map(|a| a.1.as_str()),
                Some("binary" | "enum")
            ) {
                own.insert(x);
            }
        }
        let exact = |r: &str| {
            matches!(r, "ALGEBRA" | "ADD" | "SUB" | "SUBST")
                || !indexed && matches!(r, "MUL" | "DIV")
                || indexed && matches!(r, "SUM" | "PROD" | "AT" | "CHAIN")
        };
        if cases.is_some() || sign().is_match(&s) {
            syntax(
                exact(&rule) || matches!(rule.as_str(), "DEFINE" | "AXIOM" | "CASE" | "MERGE"),
                "该规则不允许分段或符号函数",
            )?;
        }
        let local = rule == "CASE";
        let merge = rule == "MERGE";
        if rule == "SPLIT" {
            syntax(m.len() == 2, "SPLIT 只需列出变量")?;
            own = s.split(',').map(|t| clean(t.trim())).collect();
            syntax(
                own.iter().all(|x| is_axis(common, x)),
                "请列出已声明的分支变量",
            )?;
        }
        let mut tests = State::new();
        if local {
            tests = domains.when(get(&m, "when"))?;
            m.remove("when");
            let via = m.remove("via").unwrap_or_else(|| "ALGEBRA".into());
            syntax(exact(&via), "CASE 只允许精确等式规则")?;
            m.insert("rule".into(), via);
        }

        if let Some(factor) = m.get("factor") {
            row["factor"] = json!(factor);
        }
        let deps = dependencies(&m)?;
        row["references"] = json!(deps);
        let mut release = Names::new();
        if merge {
            syntax(
                m.keys().all(|x| {
                    matches!(x.as_str(), "id" | "rule" | "from" | "over") || indexed && x == "range"
                }) && !deps.is_empty()
                    && !domains.active.is_empty(),
                "MERGE 需要已展开的工况和 from 依据",
            )?;
            if let Some(over) = m.get("over").filter(|x| *x != "all") {
                release = over.split(',').map(clean).collect();
                syntax(
                    !release.is_empty() && release.is_subset(&domains.active),
                    "只能合并已展开的变量",
                )?;
            }
        }

        // 作用域仅包括结论和 when 本身依赖的工况。证明依据可以重新展开已释放的全局工况。
        let mut scope = own;
        scope.extend(tests.keys().cloned());
        let mut points: Names = scope.iter().filter(|x| point(common, x)).cloned().collect();
        if indexed && rule != "SPLIT" {
            syntax(
                scope.iter().all(|x| !x.contains('_') || point(common, x)),
                "局部工况仅支持当前项，例如 q_i",
            )?;
            syntax(
                !merge || points.is_empty(),
                "逐孔合并请使用保留指标的符号函数",
            )?;
        }
        for name in &deps {
            let fact = self.facts.get(name).ok_or_else(|| {
                (
                    "INVALID_STEP",
                    format!("无法引用 {name}，仅允许作用域内已证精确等式"),
                )
            })?;
            require(!fact.local || local || merge, "分支专属等式必须先合并")?;
            points.extend(fact.scope.iter().filter(|x| point(common, x)).cloned());
            domains.active.extend(fact.scope.iter().cloned());
        }
        // 当前项的工况不可推广为所有项同时满足的假设。
        if !points.is_empty() && rule != "SPLIT" {
            syntax(
                bounds(get(&m, "range")).map_or(false, |(lo, _, size)| {
                    size == 'k' && {
                        points
                            .iter()
                            .all(|x| lo >= common.arrays[&x[..x.len() - 2]].1)
                    }
                }),
                "逐孔条件必须在有效方程族范围内使用，合并后才能求和",
            )?;
            syntax(
                matches!(
                    get(&m, "rule"),
                    "AXIOM" | "MERGE" | "ALGEBRA" | "ADD" | "SUB" | "SUBST"
                ),
                "逐孔条件必须在方程族内核验并合并，不能直接求和、取端点或递推",
            )?;
        }
        domains.active.extend(scope.iter().cloned());
        if merge && release.is_empty() {
            release = domains.active.clone()
        }
        domains.refresh()?;
        let states = domains.states();
        self.peak = self.peak.max(states.len());
        row["checked"] = json!(states.len());
        let mut matched = Names::new();
        let mut used = Set::new();
        let mut table = Map::new();
        let mut shared = Set::new();
        let mut count = 0;
        let mut defined = Set::new();
        for w in states {
            if !tests.iter().all(|(x, v)| w.get(x) == Some(v)) {
                continue;
            }
            count += 1;
            if rule == "SPLIT" {
                continue;
            }
            row["branch"] = json!(domains.describe(w));
            let mut k = common.clone();
            k.binary = domains.sizes.keys().cloned().collect();
            k.state = w.clone();
            for name in &deps {
                let fact = &self.facts[name];
                if let Some(pair) = fact.table.get(&key(w, &fact.scope)) {
                    k.eqs.insert(name.clone(), pair.clone());
                    matched.insert(name.clone());
                }
            }
            let mut instruction = Meta::new();
            let instruction = if merge {
                if k.eqs.len() != 1 {
                    let mut seen = Set::new();
                    let hits = deps
                        .iter()
                        .filter(|x| k.eqs.contains_key(*x) && seen.insert(*x))
                        .map(|x| format!("'{x}'"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Err(("INVALID_STEP", format!("合并依据缺失或重叠，命中 [{hits}]")));
                }
                instruction.insert("id".into(), label.clone());
                instruction.insert("rule".into(), "ALGEBRA".into());
                instruction.insert("from".into(), k.eqs.keys().next().unwrap().clone());
                if let Some(range) = m.get("range") {
                    instruction.insert("range".into(), range.clone());
                }
                &instruction
            } else {
                &m
            };
            let formula = select(&s, cases.as_ref(), &k, indexed, &mut used)?;
            if indexed {
                k.point_state = points
                    .iter()
                    .map(|x| (x[..x.len() - 2].to_owned(), w[x]))
                    .collect();
                k.step_index(instruction, &formula, base)?;
            } else {
                k.step(instruction, &formula, base)?;
            }
            if let Some(pair) = k.eqs.remove(&label) {
                table.insert(key(w, &scope), pair);
            }
            if count == 1 {
                shared = k.nonzero
            } else {
                shared.retain(|x| k.nonzero.contains(x))
            }
            if rule == "DEFINE" {
                // 所有分支以同一份全局定义表开始，且每次 DEFINE 只新增一个符号。
                if count == 1 {
                    defined = k.defined;
                } else {
                    require(defined == k.defined, "分段定义必须在所有工况定义同一个符号")?;
                }
            }
        }

        row.as_object_mut().unwrap().remove("branch");
        require(count > 0, "不可达的 CASE 工况")?;
        row["checked"] = json!(count);
        if let Some(c) = cases {
            let missing: Vec<_> = (1..=c.lines.len()).filter(|i| !used.contains(i)).collect();
            require(missing.is_empty(), format!("不可达的分段行 {missing:?}"))?;
            row["case_rows"] = json!(used);
        }
        if merge {
            require(matched.len() == deps.len(), "合并引用重复或未命中")?;
            domains.active.retain(|x| !release.contains(x));
            self.facts
                .retain(|_, f| !f.local || release.is_disjoint(&f.scope));
            domains.refresh()?;
        }
        if !table.is_empty() {
            if !local && domains.active.is_empty() && scope.is_empty() {
                common.nonzero.extend(shared)
            }
            common.defined.extend(defined);
            self.facts.insert(
                label,
                Fact {
                    scope,
                    table,
                    local,
                },
            );
        }
        row["remaining"] = json!(domains.states().len());
        Ok(())
    }
}

pub(super) fn dynamic(rows: Vec<Row>, result: &mut Value, row: &mut Value) -> R<()> {
    let indexed = get(&rows[0].m, "rule") == "PARAM";
    let mut parameter_rows = 0;
    if indexed {
        parameter_rows = rows
            .iter()
            .take_while(|r| get(&r.m, "rule") == "PARAM")
            .count();
        let params: Vec<_> = rows
            .iter()
            .take(parameter_rows)
            .flat_map(|r| r.s.split(',').map(str::trim))
            .collect();
        result["parameter"] = json!(params.join(","));
        result["parameters"] = json!(params);
        result["domain"] = json!("任意正整数");
    }
    let mut dispatcher = Dispatcher {
        indexed,
        peak: 1,
        ..Default::default()
    };
    let mut ids = Names::new();
    result["peak_branches"] = json!(1);
    let total = rows.len();
    for (i, input) in rows.into_iter().enumerate() {
        let label = get(&input.m, "id");
        *row = json!({"file":if input.base{"条件"}else{"推导"},"line":input.line,"label":label,"rule":get(&input.m,"rule"),"formula":input.s});
        syntax(
            rx!(r"^[A-Za-z]\w*$").is_match(label) && ids.insert(label.into()),
            "标签无效或重复",
        )?;
        if indexed {
            syntax(
                i < parameter_rows || get(&input.m, "rule") != "PARAM",
                "规模参数须在开头连续声明",
            )?;
            for key in ["range", "shape", "dim", "start"] {
                if let Some(v) = input.m.get(key) {
                    row[key] = json!(v);
                }
            }
        }
        if let Some(when) = input.m.get("when") {
            row["when"] = json!(when);
        }
        let trailing_split = i + 1 == total && get(&input.m, "rule") == "SPLIT";
        let outcome = dispatcher.apply(input, row);
        result["peak_branches"] = json!(dispatcher.peak);
        outcome?;
        require(!trailing_split, "SPLIT 只展开工况，推导末尾缺少核验步骤")?;
        result["steps"].as_array_mut().unwrap().push(row.take());
    }
    // Explicit references only. Domain facts can be consumed implicitly.
    let steps = result["steps"].as_array().unwrap();
    let used: Set<_> = steps
        .iter()
        .flat_map(|step| step["references"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    let mut seen = Map::new();
    let mut duplicates = Vec::new();
    let mut unreferenced = Vec::new();
    for step in steps.iter().filter(|step| step["rule"] == "AXIOM") {
        let label = step["label"].as_str().unwrap();
        if !used.contains(label) {
            unreferenced.push(label);
        }
        let key = (step["formula"].as_str(), step["range"].as_str());
        let first = seen.entry(key).or_insert(label);
        if *first != label {
            duplicates.push([*first, label]);
        }
    }
    let audit = json!({"unreferenced_axioms":unreferenced,"duplicate_axioms":duplicates});
    result["audit"] = audit;
    let domains = dispatcher.domains;
    result["branches"] = json!(domains.states().len());
    result["branch_conditions"] = json!(domains
        .states()
        .iter()
        .map(|w| domains.describe(w))
        .collect::<Vec<_>>());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(label: &str, rule: &str, s: &str) -> String {
        format!("<!-- fcheck: id={label} rule={rule} -->\n$$\n{s}\n$$\n")
    }

    #[test]
    fn zero_must_be_covered_once() {
        let c = block("X", "DECLARE dim=1", "x");
        for (guards, reason) in [(r"1&x<0\\1&x>0", "未覆盖"), (r"1&x\le 0\\1&x\ge 0", "重叠")]
        {
            let p = block(
                "S",
                "ALGEBRA",
                &format!(r"1=\begin{{cases}}{guards}\end{{cases}}"),
            );
            let report = check(&c, &p);
            assert_eq!(report["status"], "INVALID_STEP", "{report}");
            assert_eq!(report["first_error"]["branch"], "x=0");
            assert!(report["first_error"]["reason"]
                .as_str()
                .unwrap()
                .contains(reason));
        }
    }

    #[test]
    fn merge_discards_local_assumptions() {
        let c = block("X", "DECLARE dim=1", "x");
        let p = block("S", "SPLIT", "x")
            + &block("N", "CASE when=x:-1", "x/x=1")
            + &block("Z", "CASE when=x:0", "1=1")
            + &block("P", "CASE when=x:1", "x/x=1")
            + &block("M", "MERGE from=N,Z,P", "1=1");
        let report = check(&c, &p);
        assert_eq!(report["status"], "VERIFIED", "{report}");
        assert_eq!(report["branches"], 1);
        for (rule, status) in [
            ("ALGEBRA", "MISSING_CONDITION"),
            ("ALGEBRA from=P", "INVALID_STEP"),
        ] {
            let report = check(&c, &(p.clone() + &block("After", rule, "x/x=1")));
            assert_eq!(report["status"], status, "{report}");
            assert_eq!(report["first_error"]["label"], "After");
        }
    }

    #[test]
    fn partial_merge_preserves_transitive_order() {
        let kind = "DECLARE kind=binary dim=1";
        let c = block("A", kind, "a")
            + &block("B", kind, "b")
            + &block("C", kind, "c")
            + &block("O", "ORDER", r"a\ge b\ge c");
        let p = block("S", "SPLIT", "a,b,c")
            + &block("I", "ALGEBRA", "1=1")
            + &block("M", "MERGE from=I over=b", "1=1");
        let report = check(&c, &p);
        assert_eq!(report["status"], "VERIFIED", "{report}");
        assert_eq!(report["peak_branches"], 4);
        assert_eq!(
            report["branch_conditions"],
            json!(["a=0，c=0", "a=1，c=0", "a=1，c=1"])
        );
    }

    #[test]
    fn local_axis_requires_a_valid_family() {
        let c = block("K", "PARAM", "k") + &block("Q", "ARRAY start=1 dim=1", "q");
        for (range, status) in [("1..k", "VERIFIED"), ("0..k", "PARSE_ERROR")] {
            let p = block("S", "SPLIT", "q_i")
                + &block("Z", &format!("CASE when=q_i:0 range={range}"), "q_i=0");
            let report = check(&c, &p);
            assert_eq!(report["status"], status, "{report}");
        }
    }
}
