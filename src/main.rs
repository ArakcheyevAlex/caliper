mod config;
mod files;
mod models;
mod report;
mod syntax;

use std::collections::BTreeMap;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

use clap::{Parser, Subcommand};

use config::Config;
use report::{Report, Rule};

#[derive(Parser)]
#[command(name = "caliper", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Report Python code structure violations without importing the project.
    Check {
        /// Exit with code 1 when findings exist.
        #[arg(long)]
        strict: bool,
        /// Disable ANSI colors.
        #[arg(long)]
        no_color: bool,
        /// Python files or directories, overriding configured paths.
        paths: Vec<PathBuf>,
    },
}

fn run() -> Result<u8, String> {
    let Command::Check {
        strict,
        no_color,
        paths,
    } = Cli::parse().command;
    let config = Config::load()?;
    let explicit = !paths.is_empty();
    let selected = files::collect(if explicit { &paths } else { &config.paths }, explicit)?;
    let cwd = env::current_dir().map_err(|e| e.to_string())?;
    let mut report = Report::new(config.limits());
    let mut index = models::Index::new(&config.source_roots, &cwd);
    let mut counts = BTreeMap::new();

    for path in &selected {
        let relative = path.strip_prefix(&cwd).unwrap_or(path);
        let parent = relative.parent().unwrap_or(&cwd);
        *counts.entry(parent).or_insert(0) += 1;
        let source =
            fs::read_to_string(path).map_err(|e| format!("{}: {e}", relative.display()))?;
        report.record(Rule::File, relative, vec![], "", files::line_count(&source));
        if let Err(e) = index.add(path, relative, &source, Some(&mut report)) {
            report.errors.push(format!("{}: {e}", relative.display()));
        }
    }
    for (parent, count) in counts {
        let dir = if parent.as_os_str().is_empty() {
            std::path::Path::new(".")
        } else {
            parent
        };
        report.record(Rule::Directory, dir, vec![], "", count);
    }
    index.report(&mut report);
    let color = !no_color && env::var_os("NO_COLOR").is_none() && io::stdout().is_terminal();
    Ok(u8::from(report.print(selected.len(), color) > 0 && strict))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
