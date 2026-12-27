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
fn example_paths() {
    for path in [
        "examples/mixed/proof.md",
        "examples/symbolic-ports/proof.md",
        "examples/multi-port/ports-24/proof.md",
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
                "--conditions=examples/basic/conditions.md",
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
        vec!["check", "examples/basic/conditions.md", "--json"],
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

#[test]
fn unicode_paths() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("核验 样例-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["conditions.md", "proof.md"] {
        std::fs::copy(format!("examples/basic/{name}"), folder.join(name)).unwrap();
    }
    let output = cli()
        .arg("check")
        .arg(folder.join("proof.md"))
        .arg("--json")
        .output()
        .unwrap();
    for name in ["conditions.md", "proof.md"] {
        std::fs::remove_file(folder.join(name)).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn help_does_not_require_input_files() {
    for args in [
        vec!["--help"],
        vec!["-h"],
        vec!["check", "--help"],
        vec!["check", "-h"],
        vec!["version", "--help"],
    ] {
        let out = cli().args(&args).output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("Usage") && text.contains("用法"));
        if args[0] == "version" {
            assert!(text.contains("fcheck version"));
        } else {
            for key in [
                "--conditions",
                "--json",
                "conditions.md",
                "stdin",
                "Exit codes",
                "退出码",
            ] {
                assert!(text.contains(key), "{text}");
            }
        }
    }
    for flag in ["--version", "-V"] {
        let out = cli().arg(flag).output().unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, cli().arg("version").output().unwrap().stdout);
    }
}
