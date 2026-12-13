use std::mem;
use std::path::Path;

use ruff_python_ast::token::{TokenKind, Tokens};
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, PythonVersion, Stmt};
use ruff_python_parser::{Mode, ParseOptions, parse};
use ruff_text_size::{Ranged, TextSize};

use crate::models::{Bindings, Model, Module};
use crate::report::{Report, Rule};

mod conditions;

pub fn analyze(
    source: &str,
    path: &Path,
    module: &str,
    package: &[String],
    report: Option<&mut Report>,
) -> Result<Module, String> {
    let options = ParseOptions::from(Mode::Module).with_target_version(PythonVersion::PY314);
    let parsed = parse(source, options).map_err(|e| e.to_string())?;
    if let Some(error) = parsed.unsupported_syntax_errors().first() {
        return Err(error.to_string());
    }
    let parsed = parsed.try_into_module().unwrap();
    let body = &parsed.syntax().body;
    let lines = Lines::new(source);
    let mut scan = Scan {
        path,
        module,
        package,
        tokens: parsed.tokens(),
        lines: &lines,
        report,
        output: Module::default(),
        scope: String::new(),
        bindings: Bindings::new(),
    };
    if let Some(report) = scan.report.as_deref_mut() {
        conditions::collect(body, path, &lines, report);
    }
    scan.visit_body(body);
    for (name, value) in scan.bindings {
        scan.output.exports.insert(join(module, &name), value);
    }
    Ok(scan.output)
}

struct Lines(Vec<usize>);

impl Lines {
    fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let mut starts = vec![0];
        for (i, &ch) in bytes.iter().enumerate() {
            if ch == b'\n' || (ch == b'\r' && bytes.get(i + 1) != Some(&b'\n')) {
                starts.push(i + 1);
            }
        }
        Self(starts)
    }

    fn at(&self, offset: TextSize) -> usize {
        self.0.partition_point(|&start| start <= offset.to_usize())
    }
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}.{name}")
    }
}

fn dotted(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Name(n) => Some(n.id.to_string()),
        Expr::Attribute(a) => Some(join(&dotted(&a.value)?, a.attr.as_str())),
        Expr::Subscript(s) => dotted(&s.value),
        _ => None,
    }
}

fn decorated(decorators: &[ast::Decorator], name: &str) -> bool {
    decorators.iter().any(|d| {
        let expr = match &d.expression {
            Expr::Call(call) => &*call.func,
            other => other,
        };
        dotted(expr).is_some_and(|s| s.rsplit('.').next() == Some(name))
    })
}

fn resolve(name: &str, bindings: &Bindings) -> Option<String> {
    let first = name.split('.').next()?;
    let target = bindings.get(first)?;
    Some(format!("{target}{}", &name[first.len()..]))
}

fn class_var(expr: &Expr, bindings: Option<&Bindings>) -> bool {
    let name = match expr {
        Expr::StringLiteral(s) if bindings.is_some() => s
            .value
            .to_str()
            .split('[')
            .next()
            .unwrap_or("")
            .trim()
            .to_owned(),
        _ => dotted(expr).unwrap_or_default(),
    };
    if matches!(name.as_str(), "ClassVar" | "typing.ClassVar") {
        return true;
    }
    bindings.is_some_and(|b| {
        matches!(
            resolve(&name, b).as_deref().unwrap_or(&name),
            "typing.ClassVar" | "typing_extensions.ClassVar"
        )
    })
}

struct Scan<'a> {
    path: &'a Path,
    module: &'a str,
    package: &'a [String],
    tokens: &'a Tokens,
    lines: &'a Lines,
    report: Option<&'a mut Report>,
    output: Module,
    scope: String,
    bindings: Bindings,
}

impl Scan<'_> {
    fn import(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Import(i) => {
                for alias in &i.names {
                    let name = alias.name.as_str();
                    if let Some(local) = &alias.asname {
                        self.bindings.insert(local.to_string(), name.into());
                    } else if let Some(root) = name.split('.').next() {
                        self.bindings.insert(root.into(), root.into());
                    }
                }
            }
            Stmt::ImportFrom(i) => {
                let mut parts = Vec::new();
                if i.level > 0 {
                    if i.level as usize > self.package.len() {
                        return;
                    }
                    let length = self.package.len() + 1 - i.level as usize;
                    parts.extend_from_slice(&self.package[..length]);
                }
                if let Some(module) = &i.module {
                    parts.push(module.to_string());
                }
                let prefix = parts.join(".");
                for alias in &i.names {
                    let local = alias.asname.as_ref().unwrap_or(&alias.name);
                    self.bindings
                        .insert(local.to_string(), join(&prefix, alias.name.as_str()));
                }
            }
            _ => {}
        }
    }

    fn enter(&mut self, name: String, body: &[Stmt]) {
        let outer = mem::replace(&mut self.scope, name);
        let bindings = self.bindings.clone();
        self.visit_body(body);
        self.bindings = bindings;
        self.scope = outer;
    }

    fn definition_line(&self, stmt: &Stmt) -> usize {
        let (offset, keyword) = match stmt {
            Stmt::FunctionDef(f) if f.is_async => (f.name.start(), TokenKind::Async),
            Stmt::FunctionDef(f) => (f.name.start(), TokenKind::Def),
            Stmt::ClassDef(c) => (c.name.start(), TokenKind::Class),
            _ => unreachable!(),
        };
        let start = self
            .tokens
            .before(offset)
            .iter()
            .rev()
            .find(|t| t.kind() == keyword)
            .map_or(stmt.start(), |t| t.start());
        self.lines.at(start)
    }

    fn class(&mut self, class: &ast::StmtClassDef, line: usize) {
        let name = join(&self.scope, class.name.as_str());
        let key = join(self.module, &name);
        let bases = class
            .bases()
            .iter()
            .filter_map(dotted)
            .filter_map(|s| resolve(&s, &self.bindings))
            .collect();
        self.bindings.insert(class.name.to_string(), key.clone());
        let outer = self.bindings.clone();
        let mut fields = std::collections::HashMap::new();
        let mut count = 0;
        for stmt in &class.body {
            self.import(stmt);
            if let Stmt::AnnAssign(a) = stmt
                && a.simple
                && let Expr::Name(target) = &*a.target
            {
                if !class_var(&a.annotation, None) {
                    count += 1;
                }
                let field = target.id.as_str();
                if !field.starts_with('_') && field != "model_config" {
                    let data = !class_var(&a.annotation, Some(&self.bindings));
                    fields.insert(field.to_owned(), data);
                }
            }
        }
        self.bindings = outer;
        if decorated(&class.decorator_list, "dataclass")
            && let Some(report) = self.report.as_deref_mut()
        {
            report.record(Rule::Dataclass, self.path, vec![line], &name, count);
        }
        self.output.classes.insert(
            key,
            Model {
                name: name.clone(),
                line,
                bases,
                fields,
            },
        );
        self.enter(name, &class.body);
    }
}

impl<'a> Visitor<'a> for Scan<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(f) => {
                let name = join(&self.scope, f.name.as_str());
                let line = self.definition_line(stmt);
                let length = self.lines.at(f.end() - TextSize::new(1)) + 1 - line;
                if let Some(report) = self.report.as_deref_mut() {
                    report.record(Rule::Function, self.path, vec![line], &name, length);
                }
                self.enter(name, &f.body);
            }
            Stmt::ClassDef(c) => self.class(c, self.definition_line(stmt)),
            Stmt::Import(_) | Stmt::ImportFrom(_) => self.import(stmt),
            _ => visitor::walk_stmt(self, stmt),
        }
    }
}
