//! Conservative sign sets for ordinary scalar expressions.
use super::*;
const NEG: u8 = 1;
const ZERO_SIGN: u8 = 2;
const POS: u8 = 4;
const ANY: u8 = NEG | ZERO_SIGN | POS;
fn bit(v: i32) -> u8 {
    1 << (v.signum() + 1)
}
fn combine_signs(a: u8, b: u8, op: char) -> u8 {
    let mut out = 0;
    for x in -1..=1 {
        for y in -1..=1 {
            if a & bit(x) == 0 || b & bit(y) == 0 {
                continue;
            }
            out |= match op {
                '+' | '-' => {
                    let rhs = if op == '-' { -y } else { y };
                    if x * rhs < 0 {
                        ANY
                    } else {
                        bit(x + rhs)
                    }
                }
                '*' => bit(x * y),
                '/' if y != 0 => bit(x * y),
                _ => ANY,
            };
        }
    }
    out
}

fn power(a: u8, p: u32) -> u8 {
    if p == 0 {
        POS
    } else if p % 2 == 1 {
        a
    } else {
        (a & ZERO_SIGN) | if a & (NEG | POS) != 0 { POS } else { 0 }
    }
}

fn comparison(s: &str) -> R<(&str, u8, &str)> {
    let op = rx!(r"\\(?:geq?|leq?)|>=|<=|>|<|≥|≤")
        .find_iter(s)
        .find(|op| !s[op.start()..].starts_with(r"\left("))
        .ok_or_else(|| ("PARSE_ERROR", "需要一个大小比较符号".into()))?;
    let mask = match op.as_str() {
        ">" => POS,
        "<" => NEG,
        ">=" | "≥" | r"\ge" | r"\geq" => POS | ZERO_SIGN,
        _ => NEG | ZERO_SIGN,
    };
    Ok((s[..op.start()].trim(), mask, s[op.end()..].trim()))
}

impl Kernel {
    pub(super) fn sign_condition(&mut self, s: &str) -> R<(String, u8)> {
        let (left, allowed, right) = comparison(s)?;
        let name = clean(left);
        syntax(
            right == "0"
                && rx!(&format!("^{NAME}$")).is_match(left)
                && matches!(
                    self.symbols.get(&name).map(|v| v.1.as_str()),
                    Some("var" | "independent" | "const")
                ),
            "SIGN 要求已声明的连续基础量与 0 比较",
        )?;
        let narrowed = self.signs.get(&name).copied().unwrap_or(ANY) & allowed;
        require(
            narrowed != 0 && (narrowed != ZERO_SIGN || !self.nonzero.contains(&E::V(name.clone()))),
            "符号条件冲突",
        )?;
        self.signs.insert(name.clone(), narrowed);
        Ok((name, narrowed))
    }

    // Call after dimension and domain checks. A sign is never a numeric magnitude.
    fn possible(&self, e: &E) -> u8 {
        let mask = match e {
            E::N(n) if n.is_zero() => ZERO_SIGN,
            E::N(n) if n.sign() == num_bigint::Sign::Minus => NEG,
            E::N(_) => POS,
            E::V(x) => self
                .state
                .get(x)
                .map(|v| bit(*v))
                .or_else(|| self.signs.get(x).copied())
                .unwrap_or(ANY),
            E::Bin(op, a, b) => combine_signs(self.possible(a), self.possible(b), *op),
            E::Pow(x, p) => power(self.possible(x), *p),
            E::F(name, _) if name == r"\exp" => POS,
            _ => ANY,
        };
        if self.nonzero.contains(e) && mask != ZERO_SIGN {
            mask & !ZERO_SIGN
        } else {
            mask
        }
    }
    pub(super) fn excludes_zero(&self, e: &E) -> bool {
        self.possible(e) & ZERO_SIGN == 0
    }
    pub(super) fn forced_zero(&self, e: &E) -> bool {
        self.possible(e) == ZERO_SIGN
    }
    // Terms of the normalized numerator/denominator have sorted factors.
    fn polynomial_sign(&self, poly: &Poly) -> u8 {
        let mut sum = ZERO_SIGN;
        for (factors, c) in poly {
            let mut term = if c < &Q::zero() { NEG } else { POS };
            let mut i = 0;
            while i < factors.len() {
                let mut j = i + 1;
                while j < factors.len() && factors[j] == factors[i] {
                    j += 1
                }
                let atom = self.possible(&factors[i]);
                term = combine_signs(term, power(atom, (j - i) as u32), '*');
                i = j;
            }
            sum = combine_signs(sum, term, '+');
        }
        sum
    }
    pub(super) fn bound(&self, s: &str, from: Option<&String>) -> R<()> {
        let (left, allowed, right) = comparison(s)?;
        let mut a = self.parse(left)?;
        let b = self.parse(right)?;
        require(
            self.dim(&a, None)? == self.dim(&b, None)? || literal_zero(&a) || literal_zero(&b),
            "不等式两侧量纲不一致",
        )?;
        if let Some(label) = from {
            let (l, r, _) = self.lookup(label)?;
            a = if a == l {
                r
            } else if a == r {
                l
            } else {
                return Err((
                    "INVALID_STEP",
                    "BOUND 左侧必须完整匹配引用等式的一侧".into(),
                ));
            };
        }
        let possible = combine_signs(self.possible(&a), self.possible(&b), '-');
        if possible & !allowed == 0 {
            return Ok(());
        }
        let (p, q) = rational(&self.specialize(&bin('-', a, b)))?;
        let normalized = combine_signs(self.polynomial_sign(&p), self.polynomial_sign(&q), '/');
        require(normalized & !allowed == 0, "现有符号条件不足以证明该不等式")
    }
}

pub(super) fn allowed(mask: u8, v: i32) -> bool {
    mask & bit(v) != 0
}
