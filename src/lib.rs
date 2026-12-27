use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{One, Zero};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
macro_rules! rx {
    ($s:expr) => {{
        static RE: once_cell::sync::Lazy<Regex> =
            once_cell::sync::Lazy::new(|| Regex::new($s).unwrap());
        &*RE
    }};
}
type Meta = Map<String, String>;
type State = Map<String, i32>;
type Dim = [i64; 4];
const ZERO: Dim = [0; 4];
type Bounds = (i32, i32);
type R<T> = Result<T, (&'static str, String)>;
fn syntax(ok: bool, msg: impl Into<String>) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(("PARSE_ERROR", msg.into()))
    }
}
fn require(ok: bool, msg: impl Into<String>) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(("INVALID_STEP", msg.into()))
    }
}
fn get<'a>(m: &'a Meta, k: &str) -> &'a str {
    m.get(k).map(String::as_str).unwrap_or("")
}
fn clean(s: &str) -> String {
    rx!(r"_\{([a-zA-Z0-9]+)\}")
        .replace_all(s, "_$1")
        .into_owned()
}
const NAME: &str = r"(?:[a-zA-Z]|\\[a-zA-Z]+)(?:_(?:\{[a-zA-Z0-9]+\}|[a-zA-Z0-9]))?";
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum E {
    Range(Vec<E>),
    N(BigInt),
    V(String),
    F(String, Box<E>),
    Bin(char, Box<E>, Box<E>),
    Pow(Box<E>, u32),
    Index(char),
    Cell(String, Vec<char>),
    Fold(bool, char, Span, Box<E>),
    Item(String, char, i32),
    Sum(Bounds, char, Box<E>),
    Product(Bounds, char, Box<E>),
    ProductKey(Bounds, std::sync::Arc<Poly>),
}
fn n(v: i32) -> E {
    E::N(v.into())
}
fn bin(op: char, a: E, b: E) -> E {
    E::Bin(op, Box::new(a), Box::new(b))
}
type Poly = Map<Vec<E>, Q>;
type Eqn = (E, E, Option<Family>);
#[derive(Default, Clone)]
struct Kernel {
    symbols: Map<String, (Dim, String, Dim)>,
    shapes: Map<String, Vec<char>>,
    arrays: Map<String, (Dim, i32)>,
    descending: Set<String>,
    state: State,
    binary: Set<String>,
    point_state: State,
    defined: Set<String>,
    signs: Map<String, u8>,
    nonzero: Set<E>,
    eqs: Map<String, Eqn>,
}
mod algebra;
use algebra::*;
mod axes;
use axes::*;
mod indexed;
use indexed::*;
mod branches;
mod rules;
mod signs;
const BREAK: &str = r"\\\\(?:\[\d+pt\])?";
struct Row {
    base: bool,
    line: usize,
    m: Meta,
    s: String,
}
fn blocks(src: &str, base: bool, rows: &mut Vec<Row>, error: &mut Value) -> R<()> {
    let file = if base { "条件" } else { "推导" };
    *error = json!({ "file": file });
    let start = rows.len();
    let mut fence = None;
    let mut m = Meta::new();
    let mut line = 0;
    let mut body = vec![];
    for (i, raw) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        let s = raw.trim();
        if line > 0 {
            if s != "$$" {
                syntax(!s.contains("$$"), "公式分隔符必须独立成行")?;
                body.push(s);
                continue;
            }
            syntax(!body.is_empty(), "空公式")?;
            let formula = body.join(" ");
            if let Some(c) = rx!(r"^\\begin\{aligned\}(.*)\\end\{aligned\}$").captures(&formula) {
                *error = json!({"file":file,"line":line,"label":m.get("id"),"rule":m.get("rule"),"formula":formula});
                syntax(
                    !formula.contains(r"\begin{cases}") && m.contains_key("id"),
                    "aligned 不能嵌套 cases 或缺少标签",
                )?;
                for (j, part) in rx!(BREAK).split(&c[1]).enumerate() {
                    syntax(
                        part.matches('&').count() <= 1
                            && (!part.contains('&') || part.contains("&=")),
                        "请用 &= 对齐每行的等号",
                    )?;
                    let mut sub = m.clone();
                    sub.insert("id".into(), format!("{}_{}", m["id"], j + 1));
                    rows.push(Row {
                        base,
                        line,
                        m: sub,
                        s: part.replace("&=", "=").trim().into(),
                    });
                }
                *error = json!({ "file": file });
            } else {
                rows.push(Row {
                    base,
                    line,
                    m: std::mem::take(&mut m),
                    s: formula,
                })
            }
            m.clear();
            body.clear();
            line = 0;
        } else if s.contains("fcheck:")
            && (fence.is_some() || s.starts_with("```") || s.starts_with("~~~"))
        {
            *error = json!({"file":file,"line":i+1});
            return Err((
                "PARSE_ERROR",
                "核验指令不能放在代码围栏内，请移除围栏".into(),
            ));
        } else if let Some((ch, len)) = fence {
            if s.len() >= len && s.chars().all(|x| x == ch) {
                fence = None
            }
        } else if let Some(t) = rx!(r"^`{3,}|^~{3,}").find(s) {
            syntax(m.is_empty(), "指令后应紧跟公式")?;
            fence = Some((s.chars().next().unwrap(), t.end()))
        } else if s == "$$" {
            line = i + 1;
            syntax(!m.is_empty(), format!("第 {line} 行大公式没有核验指令"))?
        } else if let Some(t) = s.strip_prefix("<!-- fcheck:") {
            syntax(
                m.is_empty() && t.ends_with("-->"),
                format!("第 {} 行指令格式错误", i + 1),
            )?;
            *error = json!({"file":file,"line":i+1});
            for field in t[..t.len() - 3].split_whitespace() {
                let (k, v) = field.split_once('=').unwrap_or(("", ""));
                syntax(
                    !v.is_empty() && m.insert(k.into(), v.into()).is_none(),
                    "指令参数重复或缺值",
                )?;
            }
            syntax(!m.is_empty(), "空指令")?;
            *error = json!({ "file": file });
        } else {
            syntax(
                !s.contains("$$") && !s.contains("fcheck:"),
                format!("第 {} 行指令或公式未独立成行", i + 1),
            )?;
            syntax(m.is_empty() || s.is_empty(), "指令后应紧跟公式")?
        }
    }
    syntax(
        fence.is_none() && line == 0 && m.is_empty(),
        "存在未闭合代码块、公式或悬空指令",
    )?;
    syntax(rows.len() > start, "没有可核验的公式")
}
/// Render the line format and retain the source location of each Markdown line.
fn render(src: &str, base: bool, error: &mut Value) -> R<(String, Vec<usize>)> {
    let file = if base { "条件" } else { "推导" };
    let mut md = format!("<!-- generated by fcheck -->\n# {file}\n\n");
    let mut lines = vec![0; 4];
    for (i, raw) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        *error = json!({"file":file,"line":i+1});
        syntax(
            !s.contains("$$")
                && !s.contains("fcheck:")
                && !s.contains("<!--")
                && !s.contains("-->"),
            "不能嵌入 Markdown 核验指令或分隔符",
        )?;
        let fragment = if let Some(note) = s.strip_prefix("--") {
            let note = note
                .trim()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!("> {note}\n\n")
        } else {
            let c = rx!(r"^([A-Za-z][A-Za-z0-9_]*)\s*:\s*(.+?)\s*:=\s*by\s+([A-Z]+)((?:\s+\S+)*)$")
                .captures(s)
                .ok_or(("PARSE_ERROR", "应写作 标签 : 公式 := by 规则 参数".into()))?;
            let (id, expr, rule, args) = (&c[1], c[2].trim(), &c[3], &c[4]);
            syntax(
                !expr.is_empty() && !args.contains(":=") && !args.contains('`'),
                "每行仅写一条非空公式",
            )?;
            format!("**{id}** · `{rule}{args}`\n\n<!-- fcheck: id={id} rule={rule}{args} -->\n$$\n{expr}\n$$\n\n")
        };
        lines.extend(fragment.lines().map(|_| i + 1));
        md.push_str(&fragment);
    }
    Ok((md, lines))
}

fn load_input(
    src: &str,
    base: bool,
    plain: bool,
    rows: &mut Vec<Row>,
    error: &mut Value,
) -> R<Option<String>> {
    if !plain {
        return blocks(src, base, rows, error).map(|_| None);
    }
    let (md, lines) = render(src, base, error)?;
    let start = rows.len();
    let result = blocks(&md, base, rows, error);
    if let Some(n) = error["line"].as_u64() {
        error["line"] = json!(lines[n as usize]);
    }
    for row in &mut rows[start..] {
        row.line = lines[row.line]
    }
    result.map(|_| Some(md))
}

/// 顺序核验条件和推导的 Markdown 文本，返回与命令行 --json 相同的报告。
pub fn check(conditions: &str, proof: &str) -> Value {
    check_inputs((conditions, false), (proof, false)).0
}

/// Each flag selects .fcheck input. Generated Markdown is returned in input order.
pub fn check_inputs(conditions: (&str, bool), proof: (&str, bool)) -> (Value, [Option<String>; 2]) {
    let mut rendered = [None, None];
    let mut result =
        json!({"status":"VERIFIED","rulebook_version":env!("CARGO_PKG_VERSION"),"steps":[]});
    let mut error = Value::Null;
    let mut rows = vec![];
    let outcome = load_input(conditions.0, true, conditions.1, &mut rows, &mut error)
        .map(|md| rendered[0] = md)
        .and_then(|_| load_input(proof.0, false, proof.1, &mut rows, &mut error))
        .map(|md| rendered[1] = md)
        .and_then(|_| branches::dynamic(rows, &mut result, &mut error));
    if let Err((status, msg)) = outcome {
        result["status"] = json!(status);
        error["reason"] = json!(msg);
        result["first_error"] = error
    }
    (result, rendered)
}
