use std::collections::HashMap;

use crate::bench::{BenchResult, Status};
use crate::model::{Language, Task, find_language, find_task};

fn status_label(status: &Status) -> &'static str {
    match status {
        Status::Ok => "ok",
        Status::Unavailable => "unavailable",
        Status::MissingSource => "no impl",
        Status::CompileFailed => "compile failed",
        Status::RunFailed => "run failed",
    }
}

/// Rust's checksum per task, used as the "ground truth" every other language's
/// output is compared against (no output value is hardcoded anywhere).
pub fn build_reference_map(results: &[BenchResult]) -> HashMap<&'static str, i64> {
    let mut map = HashMap::new();
    for r in results {
        if r.lang_id == "rust" {
            if let (Status::Ok, Some(checksum)) = (&r.status, r.checksum) {
                map.insert(r.task_id, checksum);
            }
        }
    }
    map
}

fn verify_label(result: &BenchResult, reference: &HashMap<&'static str, i64>) -> String {
    match result.status {
        Status::Ok => match reference.get(result.task_id) {
            Some(expected) => {
                if Some(*expected) == result.checksum {
                    "match".to_string()
                } else {
                    "MISMATCH".to_string()
                }
            }
            None => "n/a".to_string(),
        },
        _ => "-".to_string(),
    }
}

fn fmt_ms(ms: Option<f64>) -> String {
    match ms {
        Some(v) if v < 1.0 => "<1".to_string(),
        Some(v) => format!("{v:.0}"),
        None => "-".to_string(),
    }
}

pub fn print_table(results: &[BenchResult], tasks: &[&'static Task], languages: &[&'static Language]) {
    let reference = build_reference_map(results);

    let mut by_task: HashMap<&'static str, Vec<&BenchResult>> = HashMap::new();
    for r in results {
        by_task.entry(r.task_id).or_default().push(r);
    }

    for task in tasks {
        println!("\n=== {} ({}) ===", task.name, task.id);
        println!(
            "{:<12}{:<16}{:>10}{:>10}{:>10}{:>10}",
            "language", "status", "compile", "run", "total", "verify"
        );
        let entries = by_task.get(task.id).cloned().unwrap_or_default();
        for lang in languages {
            let Some(result) = entries.iter().find(|r| r.lang_id == lang.id) else {
                continue;
            };
            println!(
                "{:<12}{:<16}{:>10}{:>10}{:>10}{:>10}",
                lang.name,
                status_label(&result.status),
                fmt_ms(result.compile_ms),
                fmt_ms(result.run_ms_min),
                fmt_ms(result.total_ms()),
                verify_label(result, &reference),
            );
            if let Some(msg) = &result.message {
                println!("             -> {msg}");
            }
        }
    }

    print_summary(results, languages);
}

fn print_summary(results: &[BenchResult], languages: &[&'static Language]) {
    println!("\n=== Summary (total time across completed tasks, ms) ===");

    let mut totals: Vec<(&'static Language, f64, usize)> = Vec::new();
    for lang in languages {
        let mut total = 0.0;
        let mut completed = 0;
        for r in results.iter().filter(|r| r.lang_id == lang.id) {
            if let (Status::Ok, Some(t)) = (&r.status, r.total_ms()) {
                total += t;
                completed += 1;
            }
        }
        if completed > 0 {
            totals.push((lang, total, completed));
        }
    }
    totals.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    let rust_total = totals.iter().find(|(l, _, _)| l.id == "rust").map(|(_, t, _)| *t);

    println!("{:<12}{:>12}{:>12}{:>10}", "language", "tasks ok", "total ms", "vs rust");
    for (lang, total, completed) in &totals {
        let vs_rust = match rust_total {
            Some(rt) if rt > 0.0 => format!("{:.1}x", total / rt),
            _ => "-".to_string(),
        };
        println!("{:<12}{:>12}{:>12.0}{:>10}", lang.name, completed, total, vs_rust);
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn print_json(results: &[BenchResult]) {
    let reference = build_reference_map(results);
    let mut parts = Vec::new();

    for r in results {
        let task = find_task(r.task_id).map(|t| t.name).unwrap_or(r.task_id);
        let lang = find_language(r.lang_id).map(|l| l.name).unwrap_or(r.lang_id);
        let compile_ms = r
            .compile_ms
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "null".to_string());
        let run_ms = r
            .run_ms_min
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "null".to_string());
        let run_ms_mean = r
            .run_ms_mean
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "null".to_string());
        let total_ms = r
            .total_ms()
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "null".to_string());
        let checksum = r
            .checksum
            .map(|v| v.to_string())
            .unwrap_or_else(|| "null".to_string());
        let message = r
            .message
            .as_ref()
            .map(|m| format!("\"{}\"", json_escape(m)))
            .unwrap_or_else(|| "null".to_string());

        parts.push(format!(
            "{{\"task\":\"{}\",\"task_id\":\"{}\",\"language\":\"{}\",\"language_id\":\"{}\",\"status\":\"{}\",\"compile_ms\":{},\"run_ms_min\":{},\"run_ms_mean\":{},\"total_ms\":{},\"checksum\":{},\"verify\":\"{}\",\"message\":{}}}",
            json_escape(task),
            r.task_id,
            json_escape(lang),
            r.lang_id,
            status_label(&r.status),
            compile_ms,
            run_ms,
            run_ms_mean,
            total_ms,
            checksum,
            verify_label(r, &reference),
            message,
        ));
    }

    println!("[\n  {}\n]", parts.join(",\n  "));
}
