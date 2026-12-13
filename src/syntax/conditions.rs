use std::path::Path;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{Comprehension, Expr, MatchCase, Stmt};
use ruff_text_size::Ranged;

use super::{Lines, decorated, join};
use crate::report::{Report, Rule};

pub(super) fn collect(body: &[Stmt], path: &Path, lines: &Lines, report: &mut Report) {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    if file.starts_with("test_") || file.ends_with("_test.py") {
        tests(body, "", path, lines, report);
    }
}

fn tests(body: &[Stmt], prefix: &str, path: &Path, lines: &Lines, report: &mut Report) {
    for stmt in body {
        match stmt {
            Stmt::ClassDef(c) if c.name.as_str().starts_with("Test") => {
                tests(&c.body, &join(prefix, c.name.as_str()), path, lines, report);
            }
            Stmt::FunctionDef(f)
                if f.name.as_str().starts_with("test_")
                    && !decorated(&f.decorator_list, "fixture") =>
            {
                let mut scan = Conditions {
                    lines,
                    found: Vec::new(),
                };
                scan.visit_body(&f.body);
                scan.found.sort_unstable();
                let count = scan.found.len();
                let name = join(prefix, f.name.as_str());
                report.record(Rule::Conditions, path, scan.found, &name, count);
            }
            _ => {}
        }
    }
}

struct Conditions<'a> {
    lines: &'a Lines,
    found: Vec<usize>,
}

impl<'a> Visitor<'a> for Conditions<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::If(node) = stmt {
            self.found.push(self.lines.at(node.start()));
            for clause in &node.elif_else_clauses {
                if clause.test.is_some() {
                    self.found.push(self.lines.at(clause.start()));
                }
            }
        }
        visitor::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if matches!(expr, Expr::If(_)) {
            self.found.push(self.lines.at(expr.start()));
        }
        visitor::walk_expr(self, expr);
    }

    fn visit_comprehension(&mut self, node: &'a Comprehension) {
        for condition in &node.ifs {
            self.found.push(self.lines.at(condition.start()));
        }
        visitor::walk_comprehension(self, node);
    }

    fn visit_match_case(&mut self, node: &'a MatchCase) {
        if let Some(guard) = &node.guard {
            self.found.push(self.lines.at(guard.start()));
        }
        visitor::walk_match_case(self, node);
    }
}
