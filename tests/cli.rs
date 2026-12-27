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

#[test]
fn lookup_from_nested_directory() {
    use std::fs;
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("lookup-{}", std::process::id()));
    let child = root.join("project/sub/deep");
    fs::create_dir_all(&child).unwrap();
    fs::copy("examples/basic/conditions.md", root.join("conditions.md")).unwrap();
    fs::copy("examples/basic/proof.md", root.join("project/proof.md")).unwrap();
    let check = |args: &[&str], code| {
        let out = cli()
            .current_dir(&child)
            .arg("check")
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(code), "{r}");
    };
    check(&[], 0);
    check(&["proof.md"], 0);
    check(&["../../proof.md"], 0);
    check(&["./proof.md"], 2);
    check(&["proof.md", "--conditions", "conditions.md"], 2);
    let stdin = cli()
        .current_dir(&child)
        .args(["check", "-"])
        .stdin(fs::File::open("examples/basic/proof.md").unwrap())
        .output()
        .unwrap();
    assert!(stdin.status.success(), "{stdin:?}");
    fs::write(child.join("conditions.md"), [0xff]).unwrap();
    check(&["proof.md"], 0);
    fs::copy("examples/basic/proof.md", child.join("proof.md")).unwrap();
    check(&[], 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn plain_round_trip_and_source_locations() {
    use std::fs;
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("plain-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for name in ["conditions.fcheck", "proof.fcheck"] {
        fs::copy(
            std::path::Path::new("examples/plain").join(name),
            root.join(name),
        )
        .unwrap();
    }
    let run = |args: &[&str], code| {
        let out = cli()
            .current_dir(&root)
            .arg("check")
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(code), "{r}");
        r
    };
    run(&["--no-export"], 0);
    let path = root.join("proof.md");
    assert!(!path.exists());
    let report = run(&[], 0);
    assert_eq!(report["markdown"].as_array().unwrap().len(), 2);
    let md = run(&["proof.md"], 0);
    let steps = |mut r: Value| {
        for s in r["steps"].as_array_mut().unwrap() {
            s.as_object_mut().unwrap().remove("line");
        }
        r["steps"].take()
    };
    assert_eq!(steps(report), steps(md));
    let original = fs::read_to_string(&path).unwrap();
    assert!(original.contains("代入总压降"));
    let src = root.join("proof.fcheck");
    fs::write(&src, "-- test\r\n\r\nA : p=q := by ALGEBRA\r\n").unwrap();
    assert_eq!(run(&[], 1)["first_error"]["line"], 3);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    for bad in [
        "unparsed",
        "A : p=p := by ALGEBRA id=B",
        "A : p=p := by ALGEBRA $$",
    ] {
        fs::write(&src, format!("A : p=p := by ALGEBRA\n{bad}")).unwrap();
        assert_eq!(run(&[], 2)["first_error"]["line"], 2);
    }
    fs::write(&src, "A : p=p := by ALGEBRA").unwrap();
    run(&[], 0);
    assert_ne!(fs::read_to_string(&path).unwrap(), original);
    fs::write(&path, "handwritten").unwrap();
    run(&[], 2);
    assert_eq!(fs::read_to_string(&path).unwrap(), "handwritten");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn html_audit_and_baseline() {
    let run = |args: &[&str]| {
        cli()
            .args(["check", "examples/plain/proof.fcheck", "--no-export"])
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["--html", "--baseline", "examples/plain/conditions.fcheck"]);
    assert!(out.status.success());
    let page = String::from_utf8(out.stdout).unwrap();
    assert!(page.contains("href=\"#s-Balance\""));
    assert!(page.contains("id=\"s-Balance\""));
    let mismatch = run(&["--baseline", "examples/basic/conditions.md", "--json"]);
    assert_eq!(mismatch.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&mismatch.stdout).unwrap();
    assert_eq!(report["steps"], serde_json::json!([]));
    assert!(report["first_error"]["reason"]
        .as_str()
        .unwrap()
        .contains("基准"));
    assert_eq!(run(&["--html", "--json"]).status.code(), Some(2));
    let audit = run(&["--audit"]);
    assert!(String::from_utf8(audit.stdout)
        .unwrap()
        .contains("Step1 直接引用 Balance, Loss"));
}
