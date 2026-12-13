use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, mem};

use crate::report::{Report, Rule};
use crate::{files, syntax};

pub type Bindings = HashMap<String, String>;

pub struct Model {
    pub name: String,
    pub line: usize,
    pub bases: Vec<String>,
    pub fields: HashMap<String, bool>,
}

#[derive(Default)]
pub struct Module {
    pub classes: BTreeMap<String, Model>,
    pub exports: Bindings,
}

pub struct Index {
    roots: Vec<PathBuf>,
    loaded: HashSet<PathBuf>,
    searched: HashSet<String>,
    selected: Vec<(PathBuf, String)>,
    data: Module,
}

impl Index {
    pub fn new(roots: &[PathBuf], cwd: &Path) -> Self {
        Self {
            roots: roots
                .iter()
                .map(|p| p.canonicalize().unwrap_or_else(|_| cwd.join(p)))
                .collect(),
            loaded: HashSet::new(),
            searched: HashSet::new(),
            selected: Vec::new(),
            data: Module::default(),
        }
    }

    pub fn add(
        &mut self,
        path: &Path,
        display: &Path,
        source: &str,
        report: Option<&mut Report>,
    ) -> Result<(), String> {
        if !self.loaded.insert(path.into()) {
            return Ok(());
        }
        let local = self
            .roots
            .iter()
            .find_map(|r| path.strip_prefix(r).ok())
            .unwrap_or(path);
        let mut parts: Vec<_> = local
            .with_extension("")
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let package = parts.last().is_some_and(|p| p == "__init__");
        if package {
            parts.pop();
        }
        let module = parts.join(".");
        if !package {
            parts.pop();
        }
        let selected = report.is_some();
        let parsed = syntax::analyze(source, display, &module, &parts, report)?;
        if selected {
            for key in parsed.classes.keys() {
                self.selected.push((display.into(), key.clone()));
            }
        }
        self.data.classes.extend(parsed.classes);
        self.data.exports.extend(parsed.exports);
        Ok(())
    }

    // Only look up modules on a base's import path. Never import or execute Python.
    fn load(&mut self, module: &str) {
        if !self.searched.insert(module.into()) {
            return;
        }
        let mut relative = PathBuf::new();
        for part in module.split('.') {
            if part.is_empty() || part.contains(['/', '\\']) || files::ignored(Path::new(part)) {
                return;
            }
            relative.push(part);
        }
        for root in &self.roots {
            let path = root.join(&relative);
            for candidate in [path.join("__init__.py"), path.with_extension("py")] {
                if let Ok(real) = candidate.canonicalize()
                    && real.starts_with(root)
                    && real.is_file()
                {
                    if !self.loaded.contains(&real)
                        && let Ok(source) = fs::read_to_string(&real)
                    {
                        let _ = self.add(&real, &real, &source, None);
                    }
                    return;
                }
            }
        }
    }

    fn width(&mut self, key: &str) -> usize {
        let mut pending = vec![(key.to_owned(), HashSet::new())];
        let mut seen = HashSet::new();
        let mut names = HashMap::new();
        let mut pydantic = false;
        while let Some((current, mut aliases)) = pending.pop() {
            if !seen.insert(current.clone()) {
                continue;
            }
            if matches!(
                current.as_str(),
                "pydantic.BaseModel" | "pydantic.main.BaseModel" | "pydantic_settings.BaseSettings"
            ) {
                pydantic = true;
                continue;
            }
            if !self.data.classes.contains_key(&current) {
                let mut prefix = current.as_str();
                while let Some((parent, _)) = prefix.rsplit_once('.') {
                    self.load(parent);
                    if self.data.classes.contains_key(&current) {
                        break;
                    }
                    if let Some(target) = self.data.exports.get(prefix)
                        && target != prefix
                    {
                        // A cyclic re-export may grow the dotted name on every hop.
                        if aliases.insert(prefix.to_owned()) {
                            let next = format!("{target}{}", &current[prefix.len()..]);
                            pending.push((next, aliases));
                        }
                        break;
                    }
                    prefix = parent;
                }
            }
            if let Some(model) = self.data.classes.get(&current) {
                for (field, data) in &model.fields {
                    names.entry(field.clone()).or_insert(*data);
                }
                for base in model.bases.iter().rev() {
                    pending.push((base.clone(), HashSet::new()));
                }
            }
        }
        if pydantic {
            names.values().filter(|v| **v).count()
        } else {
            0
        }
    }

    pub fn report(mut self, report: &mut Report) {
        for (path, key) in mem::take(&mut self.selected) {
            let width = self.width(&key);
            let model = &self.data.classes[&key];
            report.record(Rule::Pydantic, &path, vec![model.line], &model.name, width);
        }
    }
}
