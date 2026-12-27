//! 通过公开接口检验错误推导能否穿过多个规则。
use fcheck::check;

fn block(id: &str, rule: &str, formula: &str) -> String {
    format!("<!-- fcheck: id={id} rule={rule} -->\n$$\n{formula}\n$$\n")
}

fn declarations() -> String {
    block("X", "DECLARE dim=1", "x")
        + &block("U", "DECLARE dim=1 kind=derived", "u")
        + &block("V", "DECLARE dim=1 kind=derived", "v")
}

#[test]
fn changing_the_defined_symbol_cannot_prove_a_contradiction() {
    let p = block(
        "D",
        "DEFINE",
        r"\begin{cases}v&x<0\\u&x\ge 0\end{cases}\overset{\mathrm{def}}{=}0",
    ) + &block("E", "DEFINE", r"v\overset{\mathrm{def}}{=}1")
        + &block("Bad", "CASE when=x:-1 via=SUB from=D,E", "0=-1");
    let report = check(&declarations(), &p);
    assert_eq!(report["status"], "INVALID_STEP", "{report}");
    assert_eq!(report["first_error"]["label"], "D");
}

#[test]
fn piecewise_definition_is_single_and_global() {
    let c = declarations();
    let p = block(
        "D",
        "DEFINE",
        r"u\overset{\mathrm{def}}{=}\begin{cases}-x&x<0\\x&x\ge 0\end{cases}",
    ) + &block("N", "CASE when=x:-1 from=D", "u=-x")
        + &block("Z", "CASE when=x:0 from=D", "u=0")
        + &block("P", "CASE when=x:1 from=D", "u=x")
        + &block("M", "MERGE from=N,Z,P", r"u=\sgn(x)*x");
    let report = check(&c, &p);
    assert_eq!(report["status"], "VERIFIED", "{report}");
    let report = check(
        &c,
        &(p + &block("Again", "DEFINE", r"u\overset{\mathrm{def}}{=}1")),
    );
    assert_eq!(report["status"], "INVALID_STEP");
    assert_eq!(report["first_error"]["label"], "Again");
}

#[test]
fn latex_command_text_cannot_open_a_branch() {
    let c = declarations()
        + &block("C", "DECLARE dim=1 kind=binary", "c")
        + &block("G", "DECLARE dim=1 kind=binary", "g")
        + &block("D", "DECLARE dim=1 kind=binary", "d");
    for (rule, formula) in [
        ("ALGEBRA", r"1=\begin{cases}1&x<0\\1&x\ge 0\end{cases}"),
        ("ALGEBRA", r"\operatorname{sgn}(x)=\sgn(x)"),
        ("DEFINE", r"u\overset{\mathrm{def}}{=}\sgn(x)"),
    ] {
        let p = block("A", rule, formula);
        let r = check(&c, &p);
        assert_eq!(r["status"], "VERIFIED", "{r}");
        assert_eq!(r["branches"], 3, "{r}");
        for name in ["c", "g", "d"] {
            let q = block("B", &format!("CASE when={name}:1"), "1=1");
            assert_eq!(check(&c, &format!("{p}{q}"))["status"], "PARSE_ERROR");
        }
    }
    let r = check(
        &c,
        &block("A", "ALGEBRA", r"c=\begin{cases}0&c=0\\1&c=1\end{cases}"),
    );
    assert_eq!(r["branches"], 2, "{r}");
}

#[test]
fn every_merge_must_cover_each_sign_exactly_once() {
    let c = declarations();
    let mut p = block("S", "SPLIT", "x");
    for (id, v) in [("N", -1), ("Z", 0), ("P", 1)] {
        p += &block(id, &format!("CASE when=x:{v}"), &format!(r"\sgn(x)={v}"));
    }
    for mask in 1..8 {
        let mut refs: Vec<_> = ["N", "Z", "P"]
            .into_iter()
            .enumerate()
            .filter_map(|(i, id)| (mask & (1 << i) != 0).then_some(id))
            .collect();
        for duplicate in [false, true] {
            if duplicate {
                refs.push(refs[0]);
            }
            let m = block(
                "M",
                &format!("MERGE from={}", refs.join(",")),
                r"\sgn(x)=\sgn(x)",
            );
            let r = check(&c, &format!("{p}{m}"));
            assert_eq!(
                r["status"],
                if mask == 7 && !duplicate {
                    "VERIFIED"
                } else {
                    "INVALID_STEP"
                },
                "{r}"
            );
        }
    }
}

#[test]
fn telescoping_requires_both_endpoints_for_all_k() {
    let c = block("K", "PARAM", "k")
        + &block("F", "ARRAY start=0 dim=1", "F")
        + &block("A", "AXIOM range=1..k", "F_i-F_{i-1}=1");
    for rhs in ["F_k-F_0", "F_k", "-F_0", "F_k-F_1", "F_0-F_k", "F_k+F_0"] {
        let p = block("T", "SUM from=A", &format!("{rhs}=k"));
        let r = check(&c, &p);
        assert_eq!(
            r["status"],
            if rhs == "F_k-F_0" {
                "VERIFIED"
            } else {
                "INVALID_STEP"
            },
            "{r}"
        );
    }
}
