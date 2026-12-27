use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Read},
    path::PathBuf,
    process::ExitCode,
};
fn help(command: Option<&str>) {
    println!(
        "fcheck {} — Engineering derivation checker / 工程公式推导核验器",
        env!("CARGO_PKG_VERSION")
    );
    if command == Some("version") {
        println!("Usage / 用法  fcheck version\nPrint the version and exit. / 输出版本号并退出。");
        return;
    }
    if command != Some("check") {
        println!("\nCommands / 命令\n  check       Verify a Markdown proof / 核验 Markdown 推导\n  version     Print the version / 查看版本");
    }
    println!(
        "
Usage / 用法
  fcheck check <proof.md|-> [--conditions FILE] [--json]

Options / 选项
  -                  Read the proof from stdin / 从标准输入读取推导
  --conditions FILE  Use one conditions file / 指定唯一条件文件
                     Default: conditions.md beside the proof / 默认使用推导同目录的 conditions.md
  --json             Print a JSON report / 输出 JSON 报告
  -h, --help         Show help / 显示帮助
  -V, --version      Print the version / 显示版本号

Examples / 示例
  fcheck check proof.md
  fcheck check proof.md --conditions conditions.md --json

Exit codes / 退出码
  0  Verified / 核验通过
  1  Verification failed / 核验未通过
  2  Input or command error / 输入或命令错误"
    );
}

fn run() -> Result<u8, String> {
    let mut args = env::args_os().skip(1);
    let (mut proof, mut cond, mut json, mut positional) = (None, None, false, false);
    let mut cmd: Option<std::ffi::OsString> = None;
    while let Some(arg) = args.next() {
        if !positional {
            if arg == "--" {
                positional = true;
                continue;
            }
            if arg == "--help" || arg == "-h" {
                help(cmd.as_deref().and_then(|s| s.to_str()));
                return Ok(0);
            }
            if arg == "--version" || arg == "-V" {
                println!("fcheck {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
            if arg == "--json" {
                json = true;
                continue;
            }
            if arg == "--conditions" || arg.to_string_lossy().starts_with("--conditions=") {
                if cond.is_some() {
                    return Err("只能指定一个条件文件".into());
                }
                cond = Some(if arg == "--conditions" {
                    PathBuf::from(args.next().ok_or("缺少条件文件")?)
                } else {
                    PathBuf::from(&arg.to_string_lossy()[13..])
                });
                continue;
            }
            if arg != "-" && arg.to_string_lossy().starts_with('-') {
                return Err("未知选项".into());
            }
        }
        if cmd.is_none() {
            cmd = Some(arg)
        } else if proof.replace(PathBuf::from(arg)).is_some() {
            return Err("多余的参数".into());
        }
    }
    match cmd.as_deref().and_then(|a| a.to_str()) {
        Some("version") => {
            println!("fcheck {}", env!("CARGO_PKG_VERSION"));
            return Ok(0);
        }
        Some("check") => {}
        _ => return Err("请指定 check 或 version".into()),
    }
    let path = proof.ok_or("请指定推导文件")?;
    let cond = cond.unwrap_or_else(|| path.with_file_name("conditions.md"));
    let read = || -> io::Result<Value> {
        let c = fs::read_to_string(&cond)?;
        let mut p = String::new();
        if path.as_os_str() == "-" {
            io::stdin().read_to_string(&mut p)?;
        } else {
            if path.canonicalize()? == cond.canonicalize()? {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "条件和推导必须分开",
                ));
            }
            p = fs::read_to_string(path)?;
        }
        Ok(fcheck::check(&c, &p))
    };
    let r=read().unwrap_or_else(|e|json!({"status":"PARSE_ERROR","steps":[],"first_error":{"reason":format!("输入错误 {e}")}}));
    let status = r["status"].as_str().unwrap();
    if json {
        println!("{r:#}")
    } else {
        println!("条件文件 {}", cond.display());
        let s = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_owned();
        for x in r["steps"].as_array().unwrap() {
            let counts = if matches!(s(x, "rule").as_str(), "MERGE" | "SPLIT") {
                format!(" [{}→{}]", x["checked"], x["remaining"])
            } else {
                String::new()
            };
            println!(
                "{} 第{}行 {} {}{} 通过  {}",
                s(x, "file"),
                x["line"],
                s(x, "label"),
                s(x, "rule"),
                counts,
                s(x, "formula")
            );
        }
        if let Some(x) = r.get("first_error") {
            println!(
                "{} {} {} {} {} {}",
                status,
                s(x, "file"),
                x.get("line").map(Value::to_string).unwrap_or_default(),
                s(x, "label"),
                s(x, "branch"),
                s(x, "reason")
            )
        } else {
            println!(
                "{}（以所列条件成立为前提），当前工况数 {} 峰值 {}",
                if r.get("parameter").is_some() {
                    "符号核验通过，k 为任意正整数"
                } else {
                    "全部核验通过"
                },
                r["branches"],
                r["peak_branches"]
            )
        }
    }
    Ok(match status {
        "VERIFIED" => 0,
        "PARSE_ERROR" => 2,
        _ => 1,
    })
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => code.into(),
        Err(e) => {
            eprintln!("{e}");
            2.into()
        }
    }
}
