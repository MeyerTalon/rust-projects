mod bench;
mod model;
mod report;

use std::path::PathBuf;
use std::process::ExitCode;

use model::{LANGUAGES, Language, TASKS, Task, find_language, find_task, language_available};

enum OutputFormat {
    Table,
    Json,
}

struct Args {
    languages: Vec<&'static Language>,
    tasks: Vec<&'static Task>,
    runs: usize,
    output: OutputFormat,
    list: bool,
}

fn print_help() {
    println!(
        r#"benchmarking - compare Rust against other languages on runtime and compile-time

USAGE:
    cargo run --release -- [OPTIONS]

OPTIONS:
    --languages <ids>   Comma-separated language ids, or "all" (default: all)
    --tasks <ids>       Comma-separated task ids, or "all" (default: all)
    --runs <n>          Times to run each program, min time is reported (default: 1)
    --output <fmt>      "table" or "json" (default: table)
    --list              List available languages and tasks, then exit
    --help              Show this message

LANGUAGES:
{}

TASKS:
{}"#,
        LANGUAGES
            .iter()
            .map(|l| format!("    {:<12} ({})", l.id, l.name))
            .collect::<Vec<_>>()
            .join("\n"),
        TASKS
            .iter()
            .map(|t| format!("    {:<18} ({})", t.id, t.name))
            .collect::<Vec<_>>()
            .join("\n"),
    );
}

fn parse_args() -> Result<Args, String> {
    let mut languages: Option<Vec<&'static Language>> = None;
    let mut tasks: Option<Vec<&'static Task>> = None;
    let mut runs = 1usize;
    let mut output = OutputFormat::Table;
    let mut list = false;

    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < raw.len() {
        let arg = raw[i].as_str();
        let (flag, inline_value) = match arg.split_once('=') {
            Some((f, v)) => (f, Some(v.to_string())),
            None => (arg, None),
        };

        let take_value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline_value {
                return Ok(v.clone());
            }
            *i += 1;
            raw.get(*i)
                .cloned()
                .ok_or_else(|| format!("{flag} requires a value"))
        };

        match flag {
            "--languages" => {
                let value = take_value(&mut i)?;
                languages = Some(parse_id_list(&value, LANGUAGES, find_language, "language")?);
            }
            "--tasks" => {
                let value = take_value(&mut i)?;
                tasks = Some(parse_id_list(&value, TASKS, find_task, "task")?);
            }
            "--runs" => {
                let value = take_value(&mut i)?;
                runs = value
                    .parse()
                    .map_err(|_| format!("invalid --runs value: {value}"))?;
            }
            "--output" => {
                let value = take_value(&mut i)?;
                output = match value.as_str() {
                    "table" => OutputFormat::Table,
                    "json" => OutputFormat::Json,
                    other => return Err(format!("invalid --output value: {other} (want table|json)")),
                };
            }
            "--list" => list = true,
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }

    Ok(Args {
        languages: languages.unwrap_or_else(|| LANGUAGES.iter().collect()),
        tasks: tasks.unwrap_or_else(|| TASKS.iter().collect()),
        runs,
        output,
        list,
    })
}

fn parse_id_list<T: 'static>(
    value: &str,
    all: &'static [T],
    find: fn(&str) -> Option<&'static T>,
    kind: &str,
) -> Result<Vec<&'static T>, String> {
    if value == "all" {
        return Ok(all.iter().collect());
    }
    value
        .split(',')
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .map(|id| find(id).ok_or_else(|| format!("unknown {kind}: {id}")))
        .collect()
}

fn list_and_exit() {
    println!("Languages:");
    for lang in LANGUAGES {
        let status = if language_available(lang) {
            "available"
        } else {
            "not found on this machine"
        };
        println!("  {:<12} {:<10} {}", lang.id, lang.name, status);
    }
    println!("\nTasks:");
    for task in TASKS {
        println!("  {:<18} {}", task.id, task.name);
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\n");
            print_help();
            return ExitCode::FAILURE;
        }
    };

    if args.list {
        list_and_exit();
        return ExitCode::SUCCESS;
    }

    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // Progress goes to stderr so stdout stays clean and pipeable (important
    // for --output json).
    eprintln!(
        "Benchmarking {} language(s) on {} task(s), {} run(s) each...",
        args.languages.len(),
        args.tasks.len(),
        args.runs
    );

    let mut results = Vec::new();
    for task in &args.tasks {
        for lang in &args.languages {
            eprint!("  {}/{} ... ", task.id, lang.id);
            use std::io::Write;
            std::io::stderr().flush().ok();

            let result = bench::run_benchmark(&root, task, lang, args.runs);
            eprintln!(
                "{}",
                match result.status {
                    bench::Status::Ok => "done".to_string(),
                    _ => format!("skipped ({})", result_status_str(&result.status)),
                }
            );
            results.push(result);
        }
    }

    match args.output {
        OutputFormat::Table => report::print_table(&results, &args.tasks, &args.languages),
        OutputFormat::Json => report::print_json(&results),
    }

    ExitCode::SUCCESS
}

fn result_status_str(status: &bench::Status) -> &'static str {
    match status {
        bench::Status::Ok => "ok",
        bench::Status::Unavailable => "unavailable",
        bench::Status::MissingSource => "no impl",
        bench::Status::CompileFailed => "compile failed",
        bench::Status::RunFailed => "run failed",
    }
}
