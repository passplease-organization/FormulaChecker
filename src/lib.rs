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
    Item(String, char, i32),
    Sum(Bounds, Box<E>),
}
fn n(v: i32) -> E {
    E::N(v.into())
}
fn bin(op: char, a: E, b: E) -> E {
    E::Bin(op, Box::new(a), Box::new(b))
}
type Poly = Map<Vec<E>, Q>;
type Eqn = (E, E, Option<Bounds>);
#[derive(Default, Clone)]
struct Kernel {
    symbols: Map<String, (Dim, String, Dim)>,
    arrays: Map<String, (Dim, i32)>,
    descending: Set<String>,
    state: State,
    binary: Set<String>,
    point_state: State,
    defined: Set<String>,
    nonzero: Set<E>,
    eqs: Map<String, Eqn>,
}
mod algebra;
use algebra::*;
mod indexed;
use indexed::*;
mod branches;
mod rules;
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
            for field in t[..t.len() - 3].split_whitespace() {
                let (k, v) = field.split_once('=').unwrap_or(("", ""));
                syntax(
                    !v.is_empty() && m.insert(k.into(), v.into()).is_none(),
                    "指令参数重复或缺值",
                )?;
            }
            syntax(!m.is_empty(), "空指令")?;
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
/// 顺序核验条件和推导的 Markdown 文本，返回与命令行 --json 相同的报告。
pub fn check(conditions: &str, proof: &str) -> Value {
    let mut result =
        json!({"status":"VERIFIED","rulebook_version":env!("CARGO_PKG_VERSION"),"steps":[]});
    let mut error = Value::Null;
    let mut rows = vec![];
    let outcome = blocks(conditions, true, &mut rows, &mut error)
        .and_then(|_| blocks(proof, false, &mut rows, &mut error))
        .and_then(|_| branches::dynamic(rows, &mut result, &mut error));
    if let Err((status, msg)) = outcome {
        result["status"] = json!(status);
        error["reason"] = json!(msg);
        result["first_error"] = error
    }
    result
}
