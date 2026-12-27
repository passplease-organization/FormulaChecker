//! Static report. Escape every input-derived field and use only local fragment links.
use serde_json::Value;
use std::collections::BTreeMap;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn print(report: &Value) {
    let status = report["status"].as_str().unwrap();
    let steps = report["steps"].as_array().unwrap();
    println!(
        r#"<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>fcheck · {status}</title>
<style>
body{{font:16px/1.65 system-ui;margin:3em auto;padding:0 1em;max-width:58em;color:#18354a;background:#f3f7fa}}
article,aside{{background:white;padding:1em;margin:1em 0;border-left:4px solid #108273;overflow-wrap:anywhere}}
article:target{{background:#fff2c9}}aside{{border-color:#b44825}}a{{color:#075b91;margin-right:.7em}}small{{color:#475f73}}code{{display:block;font-size:1.15em;margin:.5em 0}}
</style><body><h1>fcheck · {status}</h1><p>已通过 {} 步 · 结果以所列条件为前提</p>"#,
        steps.len()
    );
    if let Some(err) = report.get("first_error") {
        let line = err["line"]
            .as_u64()
            .map(|n| format!("第 {n} 行"))
            .unwrap_or_default();
        println!(
            "<aside><strong>核验失败</strong> {} {line} {} {}<code>{}</code>{}</aside>",
            field(err, "file"),
            field(err, "label"),
            field(err, "branch"),
            field(err, "formula"),
            field(err, "reason")
        );
    }
    if let Some(audit) = report.get("audit") {
        println!(
            "<p>当前工况 {} · 峰值 {}</p>",
            report["branches"], report["peak_branches"]
        );
        if let Some(step) = steps.last().filter(|s| s["rule"] == "CASE") {
            println!("<aside>末步仅在 {} 下通过</aside>", field(step, "when"));
        }
        for (key, name) in [
            ("unreferenced_axioms", "未显式引用的 AXIOM"),
            ("duplicate_axioms", "同范围重复原式"),
        ] {
            if let Some(items) = audit[key].as_array().filter(|v| !v.is_empty()) {
                print!("<aside>{name}　");
                for item in items {
                    if let Some(pair) = item.as_array() {
                        for id in pair {
                            link(id)
                        }
                        print!("　");
                    } else {
                        link(item)
                    }
                }
                println!("</aside>");
            }
        }
    }
    let mut users = BTreeMap::<&str, Vec<&Value>>::new();
    for step in steps {
        for item in step["references"].as_array().into_iter().flatten() {
            users
                .entry(item.as_str().unwrap())
                .or_default()
                .push(&step["label"]);
        }
    }
    for step in steps {
        let label = field(step, "label");
        println!(
            r#"<article id="s-{label}"><strong>{label} · {}</strong>　<small>{} 第 {} 行</small>"#,
            field(step, "rule"),
            field(step, "file"),
            step["line"]
        );
        for key in ["range", "when", "factor", "shape", "start", "dim"] {
            if step.get(key).is_some() {
                println!(" <small>{key}={}</small>", field(step, key));
            }
        }
        println!("<code>{}</code>", field(step, "formula"));
        if let Some(refs) = step["references"].as_array().filter(|v| !v.is_empty()) {
            print!("直接引用　");
            for item in refs {
                link(item)
            }
        }
        if let Some(ids) = users.get(step["label"].as_str().unwrap()) {
            print!("　被引用于　");
            for id in ids {
                link(id)
            }
        }
        println!("</article>");
    }
    println!("</body></html>");
}
fn field(row: &Value, key: &str) -> String {
    escape(row[key].as_str().unwrap_or(""))
}

fn link(item: &Value) {
    let id = escape(item.as_str().unwrap());
    print!("<a href=\"#s-{id}\">{id}</a>");
}
