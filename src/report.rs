use std::cmp::Reverse;
use std::path::{Path, PathBuf};

const TITLES: [&str; 6] = [
    "Python files per directory",
    "Lines per file",
    "Lines per function",
    "Dataclass fields",
    "Pydantic fields",
    "Conditions in tests",
];

#[derive(Clone, Copy)]
pub enum Rule {
    Directory,
    File,
    Function,
    Dataclass,
    Pydantic,
    Conditions,
}

struct Finding {
    path: PathBuf,
    lines: Vec<usize>,
    name: String,
    value: usize,
}

pub struct Report {
    limits: [usize; 6],
    sections: [Vec<Finding>; 6],
    pub errors: Vec<String>,
}

impl Report {
    pub fn new(limits: [usize; 6]) -> Self {
        Self {
            limits,
            sections: Default::default(),
            errors: Vec::new(),
        }
    }

    pub fn record(&mut self, rule: Rule, path: &Path, lines: Vec<usize>, name: &str, value: usize) {
        let i = rule as usize;
        if value > self.limits[i] {
            self.sections[i].push(Finding {
                path: path.into(),
                lines,
                name: name.into(),
                value,
            });
        }
    }

    pub fn print(mut self, files: usize, color: bool) -> usize {
        let (bold, reset) = if color {
            ("\x1b[1;36m", "\x1b[0m")
        } else {
            ("", "")
        };
        let mut summary = Vec::new();
        let mut total = 0;
        for (i, section) in self.sections.iter_mut().enumerate() {
            let code = format!("CAL{:03}", i + 1);
            let count = section.len();
            total += count;
            summary.push(format!("{code}={count}"));
            println!(
                "{bold}{code} {} (limit {}, found {count}){reset}",
                TITLES[i], self.limits[i]
            );
            section.sort_by(|a, b| {
                (Reverse(a.value), &a.path, &a.lines, &a.name).cmp(&(
                    Reverse(b.value),
                    &b.path,
                    &b.lines,
                    &b.name,
                ))
            });
            for f in section {
                print!("  {}  {}", f.value, f.path.display());
                if !f.lines.is_empty() {
                    let lines: Vec<_> = f.lines.iter().map(usize::to_string).collect();
                    print!(":{}", lines.join(", "));
                }
                if !f.name.is_empty() {
                    print!("  {}", f.name);
                }
                println!();
            }
        }
        if !self.errors.is_empty() {
            println!("Files that failed to parse:");
            for error in self.errors {
                println!("  {error}");
            }
        }
        println!("Total: {total} finding(s) in {files} file(s)");
        println!("{}", summary.join("  "));
        total
    }
}
