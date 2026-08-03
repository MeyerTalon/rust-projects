use std::fs;
use std::time::Instant;

use crate::model::{
    Language, Task, build_dir_path, compile_step, language_available, run_command,
    task_source_path,
};

pub enum Status {
    Ok,
    Unavailable,
    MissingSource,
    CompileFailed,
    RunFailed,
}

pub struct BenchResult {
    pub task_id: &'static str,
    pub lang_id: &'static str,
    pub status: Status,
    pub message: Option<String>,
    pub compile_ms: Option<f64>,
    pub run_ms_min: Option<f64>,
    pub run_ms_mean: Option<f64>,
    pub checksum: Option<i64>,
}

impl BenchResult {
    pub fn total_ms(&self) -> Option<f64> {
        self.run_ms_min
            .map(|run| run + self.compile_ms.unwrap_or(0.0))
    }
}

fn truncated(s: &[u8]) -> String {
    let text = String::from_utf8_lossy(s);
    let trimmed = text.trim();
    if trimmed.len() > 300 {
        format!("{}...", &trimmed[..300])
    } else {
        trimmed.to_string()
    }
}

pub fn run_benchmark(root: &std::path::Path, task: &Task, lang: &Language, runs: usize) -> BenchResult {
    let base = BenchResult {
        task_id: task.id,
        lang_id: lang.id,
        status: Status::Ok,
        message: None,
        compile_ms: None,
        run_ms_min: None,
        run_ms_mean: None,
        checksum: None,
    };

    if !language_available(lang) {
        return BenchResult {
            status: Status::Unavailable,
            ..base
        };
    }

    let source = task_source_path(root, task, lang);
    if !source.exists() {
        return BenchResult {
            status: Status::MissingSource,
            ..base
        };
    }

    let build_dir = build_dir_path(root, task, lang);
    if let Err(e) = fs::create_dir_all(&build_dir) {
        return BenchResult {
            status: Status::CompileFailed,
            message: Some(format!("failed to create build dir: {e}")),
            ..base
        };
    }

    let mut compile_ms = None;
    if let Some(mut step) = compile_step(lang, &source, &build_dir) {
        let start = Instant::now();
        let output = step.command.output();
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        match output {
            Ok(out) if out.status.success() => {
                compile_ms = Some(elapsed);
            }
            Ok(out) => {
                return BenchResult {
                    status: Status::CompileFailed,
                    message: Some(truncated(&out.stderr)),
                    compile_ms: Some(elapsed),
                    ..base
                };
            }
            Err(e) => {
                return BenchResult {
                    status: Status::CompileFailed,
                    message: Some(format!("failed to spawn compiler: {e}")),
                    ..base
                };
            }
        }
    }

    // Untimed warm-up run: on first launch, a freshly compiled (unsigned)
    // binary can pay a one-time OS validation cost that has nothing to do
    // with the program's actual performance. One throwaway execution avoids
    // that skew before the timed runs below.
    {
        let mut cmd = run_command(lang, &source, &build_dir);
        match cmd.output() {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                return BenchResult {
                    status: Status::RunFailed,
                    message: Some(truncated(&out.stderr)),
                    compile_ms,
                    ..base
                };
            }
            Err(e) => {
                return BenchResult {
                    status: Status::RunFailed,
                    message: Some(format!("failed to spawn program: {e}")),
                    compile_ms,
                    ..base
                };
            }
        }
    }

    let runs = runs.max(1);
    let mut run_times = Vec::with_capacity(runs);
    let mut last_stdout = Vec::new();

    for _ in 0..runs {
        let mut cmd = run_command(lang, &source, &build_dir);
        let start = Instant::now();
        let output = cmd.output();
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        match output {
            Ok(out) if out.status.success() => {
                run_times.push(elapsed);
                last_stdout = out.stdout;
            }
            Ok(out) => {
                return BenchResult {
                    status: Status::RunFailed,
                    message: Some(truncated(&out.stderr)),
                    compile_ms,
                    ..base
                };
            }
            Err(e) => {
                return BenchResult {
                    status: Status::RunFailed,
                    message: Some(format!("failed to spawn program: {e}")),
                    compile_ms,
                    ..base
                };
            }
        }
    }

    let run_ms_min = run_times.iter().cloned().fold(f64::INFINITY, f64::min);
    let run_ms_mean = run_times.iter().sum::<f64>() / run_times.len() as f64;
    let checksum = String::from_utf8_lossy(&last_stdout)
        .trim()
        .parse::<i64>()
        .ok();

    BenchResult {
        status: Status::Ok,
        compile_ms,
        run_ms_min: Some(run_ms_min),
        run_ms_mean: Some(run_ms_mean),
        checksum,
        ..base
    }
}
