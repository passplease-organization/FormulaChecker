//! Independent axis sizes, bounded indices and rectangular arrays.
use super::*;
pub(super) type Family = (i32, i32, char);
pub(super) type Span = (char, char, i32);
#[derive(Clone, Copy)]
pub(super) struct Axis {
    pub name: char,
    pub id: char,
    pub size: char,
    pub min: i32,
    pub delta: i32,
}
impl Axis {
    pub fn family((lo, hi, size): Family, name: char) -> Self {
        Self {
            name,
            id: 'i',
            size,
            min: lo,
            delta: hi,
        }
    }
}
pub(super) fn family_span((lo, hi, size): Family) -> Span {
    (char::from(b'0' + lo as u8), size, hi)
}
pub(super) fn family(s: Span) -> Option<Family> {
    if !s.1.is_ascii_lowercase() {
        return None;
    }
    Some((s.0.to_digit(10)? as i32, s.2, s.1))
}
pub(super) fn aggregate(product: bool, id: char, span: Span, body: E) -> E {
    match family(span) {
        Some((lo, hi, 'k')) if product => E::Product((lo, hi), id, Box::new(body)),
        Some((lo, hi, 'k')) => E::Sum((lo, hi), id, Box::new(body)),
        _ => E::Fold(product, id, span, Box::new(body)),
    }
}

impl Kernel {
    pub fn parameter(&self, c: char) -> bool {
        self.symbols
            .get(&c.to_string())
            .map_or(false, |v| v.1 == "parameter")
    }
    pub fn axis(
        &self,
        env: &[Axis],
        name: char,
        id: char,
        low: char,
        upper: &str,
    ) -> R<(Axis, Span)> {
        let end = upper.chars().next().unwrap();
        let delta = if upper.ends_with("-1") { -1 } else { 0 };
        let (hi, size, min_end, offset) = if self.parameter(end) {
            (end, end, 1, delta)
        } else {
            let x = env
                .iter()
                .find(|x| x.name == end)
                .ok_or(("PARSE_ERROR", "上界应为规模参数或外层指标".into()))?;
            (x.id, x.size, x.min, x.delta + delta)
        };
        let (lo, min) = if let Some(v) = low.to_digit(10) {
            syntax(
                v as i32 <= min_end + delta + 1,
                "存在比空区间更短的指标范围",
            )?;
            (low, v as i32)
        } else {
            let x = env
                .iter()
                .find(|x| x.name == low)
                .ok_or(("PARSE_ERROR", "下界指标未绑定".into()))?;
            syntax(
                self.parameter(end) && x.size == size && x.delta <= delta + 1,
                "下界与上界规模不匹配",
            )?;
            (x.id, x.min)
        };
        Ok((
            Axis {
                name,
                id,
                size,
                min,
                delta: offset,
            },
            (lo, hi, delta),
        ))
    }

    fn coordinate(&self, c: char, size: char, start: i32, env: &[Axis]) -> R<char> {
        if let Some(x) = env.iter().find(|x| x.name == c) {
            require(
                x.size == size && x.min >= start && x.delta <= 0,
                "数组轴与指标范围不匹配",
            )?;
            return Ok(x.id);
        }
        require(
            c == size || c == '1' || (start == 0 && c == '0'),
            "数组坐标越界或未绑定",
        )?;
        Ok(c)
    }
    pub fn grid(&self, name: &str, sub: &str, env: &[Axis]) -> R<E> {
        let coords: Vec<_> = sub.chars().filter(|&x| x != ',').collect();
        let shape = &self.shapes[name];
        syntax(coords.len() == shape.len(), "数组下标个数与 shape 不符")?;
        let start = self.arrays[name].1;
        Ok(E::Cell(
            name.into(),
            coords
                .into_iter()
                .zip(shape)
                .map(|(c, &s)| self.coordinate(c, s, start, env))
                .collect::<R<Vec<_>>>()?,
        ))
    }
}

pub(super) fn depends(t: &E, id: char) -> bool {
    !t.all(|x| match x {
        E::Item(_, b, _) | E::Index(b) => *b != id,
        E::Cell(_, v) => !v.contains(&id),
        E::Fold(_, _, (lo, hi, _), _) => *lo != id && *hi != id,
        _ => true,
    })
}
pub(super) fn rename(t: &E, old: char, new: char) -> E {
    let map = |x: char| if x == old { new } else { x };
    match t {
        E::Item(n, b, o) => E::Item(n.clone(), map(*b), *o),
        E::Cell(n, v) => E::Cell(n.clone(), v.iter().copied().map(map).collect()),
        E::Index(x) => E::Index(map(*x)),
        E::Fold(p, id, (lo, hi, d), a) => E::Fold(
            *p,
            *id,
            (map(*lo), map(*hi), *d),
            Box::new(rename(a, old, new)),
        ),
        _ => t.map_children(|x| rename(x, old, new)),
    }
}

pub(super) fn binding(t: &E) -> Option<(Span, char)> {
    match t {
        E::Sum((lo, hi), id, _) | E::Product((lo, hi), id, _) => {
            Some((family_span((*lo, *hi, 'k')), *id))
        }
        E::Fold(_, id, span, _) => Some((*span, *id)),
        _ => None,
    }
}
pub(super) fn endpoint(t: &E, c: char) -> E {
    evaluate_at(t, 'i', c)
}
fn evaluate_at(t: &E, id: char, c: char) -> E {
    match t {
        E::Item(name, v, d) if *v == id => {
            if let Some(v) = c.to_digit(10) {
                E::Item(name.clone(), 'n', v as i32 + d)
            } else {
                E::Item(name.clone(), c, *d)
            }
        }
        E::Index(v) if *v == id => axis_value(c),
        E::Cell(..) | E::Fold(..) => {
            let mut out = t.map_children(|x| evaluate_at(x, id, c));
            match &mut out {
                E::Cell(_, v) => {
                    for a in v {
                        if *a == id {
                            *a = c
                        }
                    }
                }
                E::Fold(_, _, (a, b, _), _) => {
                    if *a == id {
                        *a = c
                    }
                    if *b == id {
                        *b = c
                    }
                }
                _ => (),
            }
            out
        }
        _ => t.map_children(|x| evaluate_at(x, id, c)),
    }
}
pub(super) fn axis_value(c: char) -> E {
    if let Some(v) = c.to_digit(10) {
        n(v as i32)
    } else if c.is_ascii_lowercase() && c != 'i' {
        E::V(c.to_string())
    } else {
        E::Index(c)
    }
}

// A fresh canonical binder never aliases an enclosing source index.
fn canonical(product: bool, id: char, span: Span, t: E) -> E {
    let mut fresh = '\u{e000}';
    while !t.all(|node| !matches!(node,E::Fold(_,b,_,_) if *b==fresh)) {
        fresh = char::from_u32(fresh as u32 + 1).unwrap();
    }
    E::Fold(product, fresh, span, Box::new(rename(&t, id, fresh)))
}
fn prefix(x: E, power: usize) -> E {
    let next = bin('+', x.clone(), n(1));
    match power {
        0 => x,
        1 => bin('/', bin('*', x, next), n(2)),
        2 => {
            let odd = bin('+', bin('*', n(2), x.clone()), n(1));
            bin('/', bin('*', bin('*', x, next), odd), n(6))
        }
        _ => unreachable!(),
    }
}
fn count((lo, hi, d): Span, power: usize) -> E {
    bin(
        '-',
        prefix(bin('+', axis_value(hi), n(d)), power),
        prefix(bin('-', axis_value(lo), n(1)), power),
    )
}
fn monomial(mut term: Vec<E>) -> E {
    if term.is_empty() {
        return n(1);
    }
    if term.len() == 1 {
        return term.pop().unwrap();
    }
    let rest = term.split_off(term.len() / 2);
    bin('*', monomial(term), monomial(rest))
}

impl Kernel {
    pub(super) fn sum_axes(&self, p: Poly, span: Span, id: char) -> R<Poly> {
        let mut out = Poly::new();
        for (term, c) in p {
            let (moving, fixed): (Vec<_>, Vec<_>) = term.into_iter().partition(|x| depends(x, id));
            let piece = if moving.len() <= 2 && moving.iter().all(|t| *t == E::Index(id)) {
                self.poly(&count(span, moving.len()))?
            } else if let Some((lo, d, 'k')) =
                family(span).filter(|_| moving.iter().all(|t| matches!(t, E::Item(..))))
            {
                self.summation(Map::from([(moving, Q::one())]), (lo, d), id)?
            } else {
                atom(canonical(false, id, span, monomial(moving)))
            };
            out = add(out, mul(&Map::from([(fixed, c)]), &piece)?, 1);
        }
        Ok(self.reduce(out))
    }

    pub(super) fn fold(&self, product: bool, id: char, span: Span, t: &E, head: bool) -> R<Poly> {
        // Rectangles and inclusive triangles can be traversed in either order.
        // Put the row index first, or the only used index on the outside.
        if let Some((inner, j)) = binding(t) {
            let (same, body) = match t {
                E::Fold(p, _, _, x) => (*p == product, x),
                E::Sum(_, _, x) => (!product, x),
                E::Product(_, _, x) => (product, x),
                _ => unreachable!(),
            };
            let uses_cell = |row, col| !body.all(|x| !matches!(x,E::Cell(_,v) if v==&[row,col]));
            let swap = uses_cell(j, id) && !uses_cell(id, j)
                || (!depends(body, id) && (depends(body, j) || inner.0 == id));
            if same && swap && span.0 == '1' && span.2 == 0 && self.parameter(span.1) {
                let size = span.1;
                let switched = match inner {
                    ('1', b, 0) if b == id => Some((span, (j, size, 0))),
                    (a, b, 0) if a == id && b == size => Some((span, ('1', j, 0))),
                    ('1', b, 0) if self.parameter(b) => Some((inner, span)),
                    _ => None,
                };
                if let Some((outer, inside)) = switched {
                    return self.fold(
                        product,
                        j,
                        outer,
                        &aggregate(product, id, inside, *body.clone()),
                        head,
                    );
                }
            }
        }
        if !product {
            return self.sum_axes(self.expand(t, head)?, span, id);
        }
        if let E::Bin('*', a, b) = t {
            return Ok(self.reduce(mul(
                &self.fold(true, id, span, a, head)?,
                &self.fold(true, id, span, b, head)?,
            )?));
        }
        if let Some((lo, d, 'k')) = family(span) {
            if t.all(|e| match e {
                E::Cell(..) | E::Fold(..) | E::Index(_) => false,
                E::Item(_, b, _) => *b == id || matches!(b, 'n' | 'k'),
                _ => true,
            }) {
                return self.product(t, (lo, d), id, head);
            }
        }
        if *t == n(1) {
            return Ok(constant(1.into()));
        }
        // Preserve the complete body when the multiplicand depends on another axis.
        fn normalize(t: &E) -> E {
            if let Some((bounds, binder)) = binding(t) {
                let body = match t {
                    E::Sum(_, _, x) | E::Product(_, _, x) | E::Fold(_, _, _, x) => x,
                    _ => unreachable!(),
                };
                canonical(
                    matches!(t, E::Product(..) | E::Fold(true, ..)),
                    binder,
                    bounds,
                    normalize(body),
                )
            } else {
                t.map_children(normalize)
            }
        }
        Ok(atom(canonical(true, id, span, normalize(t))))
    }
}

// Symbolic exponents of M, L, T and Θ. A product adds dimensions over
// the index, whereas a sum requires a constant dimension across terms.
impl Kernel {
    pub(super) fn indexed_dim(&self, t: &E) -> R<Vec<Poly>> {
        match t {
            E::Bin(op, l, r) => {
                let a = self.indexed_dim(l)?;
                let b = self.indexed_dim(r)?;
                if matches!(op, '+' | '-') {
                    require(
                        a == b || literal_zero(l) || literal_zero(r),
                        "加减项符号量纲不一致",
                    )?;
                    return Ok(if literal_zero(l) { b } else { a });
                }
                Ok(a.into_iter()
                    .zip(b)
                    .map(|(x, y)| add(x, y, if *op == '/' { -1 } else { 1 }))
                    .collect())
            }
            E::Pow(x, p) => self
                .indexed_dim(x)?
                .into_iter()
                .map(|d| mul(&d, &constant((*p).into())))
                .collect(),
            E::Sum(_, _, x) | E::Product(_, _, x) | E::Fold(_, _, _, x) => {
                let (span, id) = binding(t).unwrap();
                let d = self.indexed_dim(x)?;
                if matches!(t, E::Product(..) | E::Fold(true, ..)) {
                    d.into_iter()
                        .map(|part| self.sum_axes(part, span, id))
                        .collect()
                } else {
                    require(
                        d.iter()
                            .all(|p| p.keys().flatten().all(|x| !depends(x, id))),
                        "求和项量纲随指标变化",
                    )?;
                    Ok(d)
                }
            }
            _ => Ok(self
                .dim(t, None)?
                .iter()
                .map(|n| constant((*n).into()))
                .collect()),
        }
    }
}

// Try extracting an endpoint from complete ranges only. Never divide by a
// boundary term, which might vanish. Avoid duplicating nested aggregates.
pub(super) fn extract_edge(t: &E, first: bool) -> E {
    if let Some((('1', size, 0), id)) = binding(t) {
        let body = match t {
            E::Sum(_, _, x) | E::Product(_, _, x) | E::Fold(_, _, _, x) => x,
            _ => unreachable!(),
        };
        if size.is_ascii_lowercase() && size != 'i' && body.all(|x| binding(x).is_none()) {
            let product = matches!(t, E::Product(..) | E::Fold(true, ..));
            let edge = evaluate_at(body, id, if first { '1' } else { size });
            let rest = aggregate(
                product,
                id,
                if first {
                    ('2', size, 0)
                } else {
                    ('1', size, -1)
                },
                *body.clone(),
            );
            return bin(if product { '*' } else { '+' }, edge, rest);
        }
    }
    t.map_children(|x| extract_edge(x, first))
}
