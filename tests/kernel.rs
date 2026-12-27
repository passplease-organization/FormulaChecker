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

#[test]
fn split_requires_a_following_step() {
    let c = declarations();
    let split = block("S", "SPLIT", "x");
    for prefix in [String::new(), block("A", "ALGEBRA", "x=x")] {
        let r = check(&c, &(prefix + &split));
        assert_eq!(r["status"], "INVALID_STEP", "{r}");
        assert_eq!(r["first_error"]["label"], "S");
    }
    let r = check(&c, &(split + &block("Z", "CASE when=x:0", "x=0")));
    assert_eq!(r["status"], "VERIFIED");
    assert_eq!(
        r["steps"].as_array().unwrap().last().unwrap()["when"],
        "x:0"
    );
}

#[test]
fn fenced_directives_cannot_silently_disappear() {
    let c = declarations();
    let p = block("A", "ALGEBRA", "x=x");
    for fence in ["```", "~~~~"] {
        let hidden = format!("{fence}md\n{}{fence}\n", block("Bad", "ALGEBRA", "1=2"));
        for r in [
            check(&c, &(p.clone() + &hidden)),
            check(&(c.clone() + &hidden), &p),
        ] {
            assert_eq!(r["status"], "PARSE_ERROR", "{r}");
            assert!(r["first_error"]["line"].is_number());
        }
    }
}

#[test]
fn a_valid_last_line_cannot_hide_an_invalid_dependency() {
    let c = declarations();
    let last = block("Last", "ALGEBRA", "1=1");
    for rule in [
        "ALGEBRA",
        "ALGEBRA from=Last",
        "ALGEBRA from=Bad",
        "ALGEBRA from=X",
        "SUBST from=Last using=X",
    ] {
        let r = check(&c, &(block("Bad", rule, "x=1") + &last));
        assert_eq!(r["status"], "INVALID_STEP", "{r}");
        assert_eq!(r["first_error"]["label"], "Bad");
    }
}

#[test]
fn audit_tracks_explicit_references_without_rejecting_redundancy() {
    let c = declarations() + &block("A", "AXIOM", "x=1") + &block("B", "AXIOM", "x=1");
    let r = check(&c, &block("E", "ALGEBRA from=A", "x=1"));
    assert_eq!(r["status"], "VERIFIED");
    assert_eq!(r["steps"][5]["references"], serde_json::json!(["A"]));
    assert_eq!(
        r["audit"]["duplicate_axioms"],
        serde_json::json!([["A", "B"]])
    );
    assert_eq!(r["audit"]["unreferenced_axioms"], serde_json::json!(["B"]));
}

#[test]
fn algebra_reports_signed_cross_term() {
    let c = declarations() + &block("Y", "DECLARE dim=1", "y");
    let r = check(&c, &block("Bad", "ALGEBRA", "(x+y)^2=x^2+y^2"));
    assert_eq!(r["status"], "INVALID_STEP");
    assert!(
        r["first_error"]["reason"]
            .as_str()
            .unwrap()
            .ends_with("2*x*y"),
        "{r}"
    );
}

#[test]
fn engineering_scale_and_bounds() {
    let c = include_str!("../examples/resistance/conditions.fcheck");
    let p = include_str!("../examples/resistance/proof.fcheck");
    let run = |c: &str, p: &str| fcheck::check_inputs((c, true), (p, true)).0;
    assert_eq!(run(c, p)["status"], "VERIFIED");
    for bad in [
        p.replace("Q>0", "Q<0"),
        p.replace("factor=p", "factor=R"),
        p.replace("p^2", "2*p^2"),
        p.replace("R+S>=R", "R+S>R"),
        p.replace("Q>0", "p>0"),
        p.replace("Q>0", "Q>p"),
    ] {
        let r = run(c, &bad);
        assert_eq!(r["status"], "INVALID_STEP", "{r}");
    }
    for op in ["DIV", "MUL"] {
        let bad = format!("Bad : p=p := by {op} from=Balance factor=S");
        assert_eq!(run(c, &bad)["status"], "MISSING_CONDITION");
    }
    let bad = run(c, "Bad : p=p := by MUL from=Balance factor=R/S");
    assert_eq!(bad["status"], "MISSING_CONDITION");
}

#[test]
fn sign_domains_preserve_zero_and_magnitude() {
    let c = declarations() + &block("S", "SIGN", r"x\ge0");
    let run = |p: &str| check(&c, p);
    let split = block("Branches", "SPLIT", "x");
    let pos = block("Pos", "CASE when=x:1", "x/x=1");
    let r = run(&(split.clone() + &pos));
    assert_eq!(r["branches"], 2, "{r}");
    assert_eq!(
        run(&(split.clone() + &pos + &block("Bad", "ALGEBRA", "x/x=1")))["status"],
        "MISSING_CONDITION"
    );
    assert_eq!(run(&block("Bad", "BOUND", "x>0"))["status"], "INVALID_STEP");
    let strict = c.clone() + &block("N", "NONZERO", r"x\ne0");
    let r = check(&strict, &(split.clone() + &block("Good", "BOUND", "x>0")));
    assert_eq!(r["branches"], 1, "{r}");
    assert_eq!(
        check(&strict, &(split + &block("Bad", "ALGEBRA", "x=1")))["status"],
        "INVALID_STEP"
    );
    let p = block("Check", "BOUND", "x^2>=0");
    assert_eq!(
        check(&(c + &block("Conflict", "SIGN", "x<0")), &p)["status"],
        "INVALID_STEP"
    );
    assert_eq!(
        check(
            &declarations(),
            &(p + &block("Use", "ALGEBRA from=Check", "x=x"))
        )["status"],
        "INVALID_STEP"
    );
}

#[test]
fn signed_bounds_and_cancellation() {
    let c = declarations() + &block("Y", "DECLARE dim=1", "y") + &block("S", "SIGN", "y<0");
    for (formula, status) in [
        ("x^2>=0", "VERIFIED"),
        ("x^2>0", "INVALID_STEP"),
        ("y^3<0", "VERIFIED"),
        ("1/y<0", "VERIFIED"),
        ("x-y>x", "VERIFIED"),
        ("x+y>x", "INVALID_STEP"),
        ("y-y<0", "INVALID_STEP"),
        ("1/x>0", "MISSING_CONDITION"),
        ("x^2+1>0", "VERIFIED"),
        ("x^2-1>=0", "INVALID_STEP"),
    ] {
        let r = check(&c, &block("Q", "BOUND", formula));
        assert_eq!(r["status"], status, "{formula} {r}");
    }
}

#[test]
fn division_requires_nonzero_in_each_case() {
    let c = declarations() + &block("Y", "DECLARE dim=1", "y") + &block("A", "AXIOM", "x*y=x");
    let split = block("Split", "SPLIT", "x");
    for (sign, status) in [
        ("1", "VERIFIED"),
        ("-1", "VERIFIED"),
        ("0", "MISSING_CONDITION"),
    ] {
        let p = split.clone()
            + &block(
                "D",
                &format!("CASE when=x:{sign} via=DIV from=A factor=x"),
                "y=1",
            );
        let r = check(&c, &p);
        assert_eq!(r["status"], status, "{r}");
    }
}

fn aggregate(statement: &str) -> serde_json::Value {
    fcheck::check_inputs(
        (
            include_str!("../examples/aggregates/conditions.fcheck"),
            true,
        ),
        (statement, true),
    )
    .0
}

#[test]
fn products_preserve_zero_and_endpoints() {
    for formula in [
        r"\prod_{i=1}^k(2)=2^k",
        r"\prod_{i=0}^k(2)=2^{k+1}",
        r"\prod_{i=1}^k(1)=1",
        r"\prod_{i=1}^k(0)=0",
        r"\prod_{i=2}^k(1)=1",
        r"\prod_{i=2}^k(A_{i-1})=\prod_{j=1}^{k-1}(A_j)",
        r"\prod_{i=1}^k(2)=2*\prod_{j=1}^{k-1}(2)",
        r"\prod_{i=1}^k((1+A_i)*B_i)=\prod_{j=1}^k(1+A_j)*\prod_{i=1}^k(B_i)",
        r"\prod_{i=1}^k(A_i^2)=\prod_{j=1}^k(A_j)^2",
    ] {
        let r = aggregate(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "VERIFIED", "{formula} {r}");
    }
    for formula in [
        r"\prod_{i=2}^k(0)=0",
        r"\prod_{i=2}^k(0)=1",
        r"\prod_{i=1}^k(A_i)=\prod_{i=1}^{k-1}(A_i)",
        r"\prod_{i=1}^k(A_i+B_i)=\prod_{i=1}^k(A_i)+\prod_{i=1}^k(B_i)",
        r"\prod_{i=1}^k(A_i)=A_k*\prod_{i=2}^k(A_i)",
    ] {
        let r = aggregate(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "INVALID_STEP", "{formula} {r}");
    }
}

#[test]
fn aggregate_scope_and_limits() {
    for formula in [
        r"\sum_{i=1}^k(\sum_{j=1}^k(\sum_{h=1}^k(1)))=k^3",
        r"\sum_{i=1}^k(\sum_{j=2}^k(A_i))=(k-1)*\sum_{i=1}^k(A_i)",
        r"\sum_{i=1}^k(\sum_{j=2}^k(A_i*(B_j-B_{j-1})))=\sum_{i=1}^k(A_i)*(B_k-B_1)",
        r"\sum_{i=1}^k(A_i*\prod_{j=1}^k(B_j))=\sum_{i=1}^k(A_i)*\prod_{j=1}^k(B_j)",
    ] {
        let r = aggregate(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "VERIFIED", "{formula} {r}");
    }
    for formula in [
        r"\sum_{i=1}^k(\sum_{i=1}^k(A_i))=0",
        r"\sum_{i=1}^k(\sum_{j=1}^k(A_j)+A_j)=0",
        r"\prod_{k=1}^k(B_k)=1",
    ] {
        let r = aggregate(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "PARSE_ERROR", "{formula} {r}");
    }
    for formula in [
        r"\sum_{i=1}^k(\prod_{j=1}^k(A_i*B_j))=1",
        r"\sum_{i=1}^k(\sum_{j=1}^i(A_j))=1",
        r"\sum_{i=1}^k(\sum_{j=1}^k(A_i*B_i))=\sum_{i=1}^k(A_i)*\sum_{j=1}^k(B_j)",
        r"\prod_{i=1}^k(A_{i-1})=1",
    ] {
        assert_eq!(
            aggregate(&format!("Test : {formula} := by ALGEBRA"))["status"],
            "INVALID_STEP"
        );
    }
}

#[test]
fn aggregate_rules_and_substitution() {
    let p = include_str!("../examples/aggregates/proof.fcheck");
    let bad = p.replace(r"*\prod_{i=1}^{k}(B_i)", "");
    assert_eq!(aggregate(&bad)["status"], "INVALID_STEP");
    let subst = format!(
        "{p}\nReplace : {}",
        r"\prod_{j=1}^k(A_j*B_j)=\prod_{i=1}^k(A_i)*\prod_{i=1}^k(B_i) := by SUBST from=Cascade using=Stage"
    );
    assert_eq!(aggregate(&subst)["status"], "VERIFIED");
    let c =
        "K : k := by PARAM\nL : X := by ARRAY start=1 dim=L\nF : X_i=X_i := by AXIOM range=1..k";
    for s in [
        r"Test : \prod_{i=1}^k(X_i)=1 := by ALGEBRA",
        "Test : 1=1 := by PROD from=F",
    ] {
        assert_eq!(
            fcheck::check_inputs((c, true), (s, true)).0["status"],
            "INVALID_STEP"
        );
    }
}

fn grid(p: &str) -> serde_json::Value {
    fcheck::check_inputs(
        (include_str!("../examples/grid/conditions.fcheck"), true),
        (p, true),
    )
    .0
}

#[test]
fn independent_axes_and_grid_boundaries() {
    let r = grid(include_str!("../examples/grid/proof.fcheck"));
    assert_eq!(r["status"], "VERIFIED", "{r}");
    assert_eq!(r["parameters"], serde_json::json!(["m", "n", "k"]));
    for formula in [
        r"\sum_{i=1}^m(\sum_{j=1}^n(A_{j,i}))=0",
        r"\sum_{i=1}^m(\sum_{j=1}^m(A_{i,j}))=0",
        r"A_{0,n}=A_{0,n}",
        r"A_{n,m}=A_{n,m}",
        r"\sum_{i=1}^m(\sum_{j=1}^n(1))=m^2",
        r"\sum_{i=1}^k(\sum_{j=1}^i(B_{ij}))=\sum_{i=1}^k(\sum_{j=1}^{i-1}(B_{ij}))",
        r"\sum_{i=1}^k(\sum_{j=1}^i(B_{ij}))=\sum_{i=1}^k(\sum_{j=1}^i(B_{ji}))",
    ] {
        let r = grid(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "INVALID_STEP", "{formula} {r}");
    }
    for formula in [
        r"\sum_{i=1}^m(\sum_{j=i}^n(1))=0",
        r"\sum_{i=0}^m(\sum_{j=1}^{i-1}(1))=0",
        r"\sum_{i=1}^x(1)=0",
        r"A_m=A_m",
    ] {
        let r = grid(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "PARSE_ERROR", "{formula} {r}");
    }
}

#[test]
fn engineering_counts_products_and_units() {
    for formula in [
        r"\sum_{i=1}^k(\sum_{j=1}^i(1))=k*(k+1)/2",
        r"\sum_{i=1}^m(\sum_{j=i}^m(1))=m*(m+1)/2",
        r"\sum_{i=1}^m(i^2)=m*(m+1)*(2*m+1)/6",
        r"\sum_{i=1}^m(\prod_{j=1}^n(P_i))=\sum_{i=1}^m(P_i^n)",
        r"\prod_{i=1}^k(h)=h^k",
        r"\prod_{i=1}^m(h)=h^m",
        r"\prod_{i=1}^m(P_i)=P_m*\prod_{i=1}^{m-1}(P_i)",
        r"\sum_{i=1}^m(P_i)=P_1+\sum_{i=2}^m(P_i)",
        r"\sum_{i=1}^m(\sum_{j=1}^n(A_{i,j}*G_{i,j}))=\sum_{j=1}^n(\sum_{i=1}^m(A_{i,j}*G_{i,j}))",
        r"\prod_{i=1}^m(\prod_{j=1}^i(h))=\prod_{j=1}^m(\prod_{i=j}^m(h))",
    ] {
        let r = grid(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "VERIFIED", "{formula} {r}");
    }
    for formula in [
        r"\prod_{i=1}^m(h)=h^n",
        r"\prod_{i=1}^m(h)=h",
        r"\sum_{i=1}^m(\prod_{j=1}^i(h))=0",
        r"\prod_{i=1}^m(h)+h^n=0",
    ] {
        let r = grid(&format!("Test : {formula} := by ALGEBRA"));
        assert_eq!(r["status"], "INVALID_STEP", "{formula} {r}");
        assert!(r["first_error"]["reason"]
            .as_str()
            .unwrap()
            .contains("量纲"));
    }
}

#[test]
fn non_k_families() {
    let c="M : m := by PARAM\nN : n := by PARAM\nX : x := by ARRAY start=1 shape=m dim=L\nL : h := by DECLARE dim=L\nF : x_i=h := by AXIOM range=1..m";
    let run = |s: &str| fcheck::check_inputs((c, true), (s, true)).0;
    for p in [
        r"All : \prod_{i=1}^m(x_i)=h^m := by PROD from=F",
        r"All : \sum_{i=1}^m(x_i)=m*h := by SUM from=F",
        r"Last : x_m=h := by AT from=F at=m",
    ] {
        let r = run(p);
        assert_eq!(r["status"], "VERIFIED", "{r}");
    }
    assert_ne!(
        run("Last : x_m=h := by AT from=F at=n")["status"],
        "VERIFIED"
    );
}
