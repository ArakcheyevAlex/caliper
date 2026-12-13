use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Project {
    tool: Tools,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Tools {
    caliper_lint: Config,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    pub paths: Vec<PathBuf>,
    pub source_roots: Vec<PathBuf>,
    pub max_package_files: NonZeroUsize,
    pub max_file_lines: NonZeroUsize,
    pub max_function_lines: NonZeroUsize,
    pub max_dataclass_fields: NonZeroUsize,
    pub max_pydantic_fields: NonZeroUsize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            paths: vec!["app".into(), "tests".into()],
            source_roots: vec![".".into()],
            max_package_files: NonZeroUsize::new(10).unwrap(),
            max_file_lines: NonZeroUsize::new(600).unwrap(),
            max_function_lines: NonZeroUsize::new(70).unwrap(),
            max_dataclass_fields: NonZeroUsize::new(6).unwrap(),
            max_pydantic_fields: NonZeroUsize::new(10).unwrap(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let source = match fs::read_to_string("pyproject.toml") {
            Ok(source) => source,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("pyproject.toml: {e}")),
        };
        let project: Project =
            toml::from_str(&source).map_err(|e| format!("pyproject.toml: {e}"))?;
        let config = project.tool.caliper_lint;
        for (key, paths) in [
            ("paths", &config.paths),
            ("source-roots", &config.source_roots),
        ] {
            if paths.is_empty() || paths.iter().any(|p| p.as_os_str().is_empty()) {
                return Err(format!("pyproject.toml: {key} requires non-empty paths"));
            }
        }
        Ok(config)
    }

    pub fn limits(&self) -> [usize; 6] {
        [
            self.max_package_files.get(),
            self.max_file_lines.get(),
            self.max_function_lines.get(),
            self.max_dataclass_fields.get(),
            self.max_pydantic_fields.get(),
            0,
        ]
    }
}
