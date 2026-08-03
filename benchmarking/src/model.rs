use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Task {
    pub id: &'static str,
    pub name: &'static str,
}

pub const TASKS: &[Task] = &[
    Task {
        id: "count",
        name: "Number Counting",
    },
    Task {
        id: "fibonacci",
        name: "Fibonacci (naive recursion)",
    },
    Task {
        id: "matrix_multiply",
        name: "Matrix Multiplication",
    },
    Task {
        id: "prime_sieve",
        name: "Prime Sieve",
    },
    Task {
        id: "sorting",
        name: "Sorting",
    },
    Task {
        id: "mandelbrot",
        name: "Mandelbrot Set",
    },
];

pub struct Language {
    pub id: &'static str,
    pub name: &'static str,
    pub source_file: &'static str,
    /// Binaries that must be present on PATH for this language to run at all.
    pub required_binaries: &'static [&'static str],
}

pub const LANGUAGES: &[Language] = &[
    Language {
        id: "rust",
        name: "Rust",
        source_file: "main.rs",
        required_binaries: &["rustc"],
    },
    Language {
        id: "c",
        name: "C",
        source_file: "main.c",
        required_binaries: &["gcc"],
    },
    Language {
        id: "cpp",
        name: "C++",
        source_file: "main.cpp",
        required_binaries: &["g++"],
    },
    Language {
        id: "python",
        name: "Python",
        source_file: "main.py",
        required_binaries: &["python3"],
    },
    Language {
        id: "javascript",
        name: "JavaScript",
        source_file: "main.js",
        required_binaries: &["node"],
    },
    Language {
        id: "java",
        name: "Java",
        source_file: "Main.java",
        required_binaries: &["javac", "java"],
    },
];

pub fn find_task(id: &str) -> Option<&'static Task> {
    TASKS.iter().find(|t| t.id == id)
}

pub fn find_language(id: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.id == id)
}

/// Returns true if `binary` is runnable on this machine.
pub fn binary_available(binary: &str) -> bool {
    Command::new(binary).arg("--version").output().is_ok()
}

pub fn language_available(lang: &Language) -> bool {
    lang.required_binaries.iter().all(|b| binary_available(b))
}

/// A compile step: the command to run, and the path to the resulting artifact
/// (used as the executable for the run step). `None` if the language is
/// interpreted and has no separate compile step.
pub struct CompileStep {
    pub command: Command,
}

pub fn compile_step(lang: &Language, source: &Path, build_dir: &Path) -> Option<CompileStep> {
    let bin_path = build_dir.join("prog");
    let command = match lang.id {
        "rust" => {
            let mut cmd = Command::new("rustc");
            cmd.args(["-O", "-o"]).arg(&bin_path).arg(source);
            cmd
        }
        "c" => {
            let mut cmd = Command::new("gcc");
            // -ffp-contract=off: without it clang/gcc may fuse patterns like
            // `x*x + y*y` into a single FMA instruction with different
            // rounding than the other languages use, which can make
            // floating-point-sensitive tasks (mandelbrot) disagree by a
            // handful of iterations near the set boundary.
            cmd.args(["-O2", "-ffp-contract=off", "-o"])
                .arg(&bin_path)
                .arg(source)
                .arg("-lm");
            cmd
        }
        "cpp" => {
            let mut cmd = Command::new("g++");
            cmd.args(["-O2", "-ffp-contract=off", "-o"])
                .arg(&bin_path)
                .arg(source);
            cmd
        }
        "java" => {
            let mut cmd = Command::new("javac");
            cmd.args(["-d"]).arg(build_dir).arg(source);
            cmd
        }
        "python" | "javascript" => return None,
        other => panic!("no compile step defined for language '{other}'"),
    };
    Some(CompileStep { command })
}

pub fn run_command(lang: &Language, source: &Path, build_dir: &Path) -> Command {
    let bin_path = build_dir.join("prog");
    match lang.id {
        "rust" | "c" | "cpp" => Command::new(bin_path),
        "java" => {
            let mut cmd = Command::new("java");
            cmd.args(["-cp"]).arg(build_dir).arg("Main");
            cmd
        }
        "python" => {
            let mut cmd = Command::new("python3");
            cmd.arg(source);
            cmd
        }
        "javascript" => {
            let mut cmd = Command::new("node");
            cmd.arg(source);
            cmd
        }
        other => panic!("no run command defined for language '{other}'"),
    }
}

pub fn task_source_path(root: &Path, task: &Task, lang: &Language) -> PathBuf {
    root.join("tasks")
        .join(task.id)
        .join(lang.id)
        .join(lang.source_file)
}

pub fn build_dir_path(root: &Path, task: &Task, lang: &Language) -> PathBuf {
    root.join("build").join(task.id).join(lang.id)
}
