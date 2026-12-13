use std::fs;
use std::process::Command;

use tempfile::TempDir;

struct Project(TempDir);

impl Project {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_caliper"))
            .current_dir(self.0.path())
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.contains('\x1b'));
        if code == 2 {
            String::from_utf8(output.stderr).unwrap()
        } else {
            stdout
        }
    }

    fn check(&self) -> String {
        self.run(&["check"], 0)
    }
}

#[test]
fn command_and_errors() {
    let p = Project::new();
    assert!(p.run(&["--help"], 0).contains("check"));
    assert!(p.run(&["--version"], 0).contains(env!("CARGO_PKG_VERSION")));
    assert!(p.run(&["check", "--wat"], 2).contains("--wat"));
    assert!(p.run(&["check", "missing"], 2).contains("missing"));
    for key in [
        "unknown = 1",
        "max-file-lines = 0",
        "max-package-files = -1",
    ] {
        p.write("pyproject.toml", &format!("[tool.caliper-lint]\n{key}"));
        assert!(p.run(&["check"], 2).contains("pyproject.toml"));
    }
}

#[test]
fn directory_threshold_deduplication_and_explicit_paths() {
    let p = Project::new();
    for i in 0..10 {
        p.write(&format!("pkg/{i}.py"), "");
    }
    p.write("pkg/sub/a.py", "");
    p.write("pkg/.venv/ignored.py", "");
    p.write("app/other.py", "");
    assert!(p.run(&["check", "pkg"], 0).contains("0 finding(s) in 11"));
    p.write("pkg/__init__.py", "");
    let out = p.run(&["check", "--strict", "pkg", "pkg/0.py"], 1);
    assert!(out.contains("  11  pkg\n"));
    assert!(out.contains("1 finding(s) in 12"));
}

#[test]
fn lines_before_parsing_and_strict_syntax_errors() {
    let p = Project::new();
    p.write("app/error.py", "def (");
    assert!(p.run(&["check", "--strict"], 0).contains("failed to parse"));
    p.write("app/ok.py", &"# café\r\n".repeat(600));
    p.write("app/long.py", &format!("{}pass", "\n".repeat(600)));
    p.write("app/error.py", &format!("{}def (", "\r".repeat(600)));
    let out = p.check();
    assert!(out.contains("  601  app/error.py\n  601  app/long.py"));
    assert!(out.contains("2 finding(s) in 3"));
}

#[test]
fn configured_limits_and_python_line_boundaries() {
    let p = Project::new();
    p.write(
        "pyproject.toml",
        "[tool.caliper-lint]\npaths=['lib']\nmax-file-lines=2",
    );
    p.write("lib/sample.py", "# a\u{2028}b\u{85}c\n");
    assert!(p.check().contains("  3  lib/sample.py"));
}

#[test]
fn decorated_functions_and_dataclasses() {
    let p = Project::new();
    p.write(
        "app/func.py",
        &format!(
            "class A:\n    @decorator\n    async def work(self):\n{}    def short(self):\n{}",
            "        pass\n".repeat(70),
            "        pass\n".repeat(69)
        ),
    );
    p.write("app/types.py", &format!(
        "@dataclass\nclass Fine:\n{}    c: ClassVar[int]\n    d: typing.ClassVar[int]\n@dataclasses.dataclass(frozen=True)\nclass Big:\n{}",
        fields(6), fields(7)
    ));
    let out = p.check();
    assert!(out.contains("  71  app/func.py:3  A.work"));
    assert!(out.contains("  7  app/types.py:12  Big"), "{out}");
    assert!(out.contains("2 finding(s)"));
}

#[test]
fn nested_tests_and_duplicate_condition_lines() {
    let p = Project::new();
    let source = r#"def helper():
    if x: pass
@pytest.fixture()
def test_fixture():
    if x: pass
class TestOuter:
    class TestInner:
        @mark(1 if x else 2)
        async def test_case(self):
            if x: pass
            elif y: pass
            z = [a if b else c for a in xs if a if b]
            match z:
                case _ if x: pass
            def nested():
                return (i for i in z if i)
def test_loop():
    for x in xs: pass
"#;
    p.write("tests/logic_test.py", source);
    p.write("tests/other.py", source);
    let out = p.check();
    assert!(out.contains(
        "  7  tests/logic_test.py:10, 11, 12, 12, 12, 14, 16  TestOuter.TestInner.test_case"
    ));
    assert!(out.contains("1 finding(s) in 2"));
}

fn fields(count: usize) -> String {
    (0..count).map(|i| format!("    x{i}: int\n")).collect()
}

#[test]
fn only_wide_models_and_data_fields() {
    let p = Project::new();
    p.write("app/a.py", &format!(
        "from pydantic.main import BaseModel as B\nclass Wide(B):\n{}    model_config: dict\n    _hidden: int\n    @computed_field\n    @property\n    def value(self): ...\nclass Fine(B):\n{}class Plain(Unknown):\n{}",
        fields(11), fields(10), fields(12)
    ));
    let out = p.check();
    assert!(out.contains("  11  app/a.py:2  Wide"));
    assert!(out.contains("1 finding(s)"));
}

#[test]
fn cross_module_reexports_and_parameterized_bases() {
    let p = Project::new();
    p.write(
        "pyproject.toml",
        "[tool.caliper-lint]\nsource-roots=['src']",
    );
    p.write(
        "src/pkg/base.py",
        &format!(
            "import pydantic_settings as s\nclass Config(s.BaseSettings):\n{}",
            fields(8)
        ),
    );
    p.write("src/pkg/__init__.py", "from .base import Config as Parent");
    p.write("src/pkg/a.py", "from pkg import Parent as P\nclass Form(P[int]):\n    x0: str\n    a: int\n    b: str\n    c: int\n    d: int");
    for path in ["src", "src/pkg/a.py"] {
        let out = p.run(&["check", path], 0);
        assert!(out.contains("  12  src/pkg/a.py:2  Form"));
        assert!(out.contains("1 finding(s)"));
    }
}

#[test]
fn selected_child_and_classvar_override() {
    let p = Project::new();
    p.write(
        "app/parent.py",
        &format!(
            "import pydantic\nclass Parent(pydantic.BaseModel):\n{}",
            fields(11)
        ),
    );
    p.write(
        "app/child.py",
        "from .parent import Parent\nclass Child(Parent):\n    y: str",
    );
    let out = p.run(&["check", "app/child.py"], 0);
    assert!(out.contains("  12  app/child.py:2  Child"));
    assert!(out.contains("1 finding(s) in 1"));
    p.write("app/child.py", "from .parent import Parent\nimport typing_extensions as te\nclass Child(Parent):\n    x0: 'te.ClassVar[int]'");
    assert!(
        p.run(&["check", "app/child.py"], 0)
            .contains("0 finding(s)")
    );
    assert!(p.check().contains("1 finding(s)"));
}

#[test]
fn scoped_imports_nested_bases_and_cycles() {
    let p = Project::new();
    p.write("app/models.py", &format!(
        "def factory():\n    from pydantic import BaseModel as B\n    from typing import ClassVar as Shared\n    class N:\n        class Root(B):\n            c: Shared[int]\n            item: int\n        class Child(Root):\n{}class Other(B):\n{}",
        fields(10).replace("    ", "            "), fields(12)
    ));
    p.write("app/a.py", "from .b import B\nclass A(B): pass");
    p.write("app/b.py", "from .a import A\nclass B(A): pass");
    let out = p.check();
    assert!(out.contains("  11  app/models.py:8  factory.N.Child"));
    assert!(out.contains("1 finding(s)"));
}
