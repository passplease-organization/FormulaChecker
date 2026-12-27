use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_fcheck"))
}

#[test]
fn version() {
    let out = cli().arg("version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        concat!("fcheck ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unicode_paths() {
    for path in [
        "混合核验/proof.md",
        "符号多孔核验/proof.md",
        "多孔核验/24孔/proof.md",
    ] {
        let out = cli().args(["check", path, "--json"]).output().unwrap();
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(0), "{r}");
        assert_eq!(r["status"], "VERIFIED");
        assert_eq!(r["rulebook_version"], env!("CARGO_PKG_VERSION"));
    }
}

#[test]
fn stdin_bom_crlf_and_exit_codes() {
    for (expr, code, status) in [
        ("x=x", 0, "VERIFIED"),
        ("x=1", 1, "INVALID_STEP"),
        ("x=(", 2, "PARSE_ERROR"),
    ] {
        let mut child = cli()
            .args([
                "check",
                "-",
                "--conditions=examples/conditions.md",
                "--json",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            child.stdin.take().unwrap(),
            "\u{feff}<!-- fcheck: id=Check rule=ALGEBRA -->\r\n$$\r\n{expr}\r\n$$\r\n"
        )
        .unwrap();
        let out = child.wait_with_output().unwrap();
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(code), "{r}");
        assert_eq!(r["status"], status);
    }
}

#[test]
fn input_errors() {
    for args in [
        vec!["check", "examples/conditions.md", "--json"],
        vec!["check", "examples/missing.md", "--json"],
    ] {
        let out = cli().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(r["status"], "PARSE_ERROR");
    }
    assert_eq!(
        cli()
            .args(["check", "x", "--conditions", "a", "--conditions", "b"])
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn grouped_chains_have_a_shared_depth_limit() {
    let c = "<!-- fcheck: id=X rule=DECLARE dim=1 -->\n$$\nx\n$$";
    let chain = "+x".repeat(70);
    let p = format!("<!-- fcheck: id=A rule=ALGEBRA -->\n$$\n(x{chain}){chain}=0\n$$");
    let report = fcheck::check(c, &p);
    assert_eq!(report["status"], "RESOURCE_LIMIT");
}
