# Caliper

Find oversized Python modules, functions and models, and see where tests branch.
Caliper reads source files without importing your project. It needs no application dependencies.

## Quick start

Install the **caliper-lint** distribution. Its command is `caliper`. Another distribution
named `caliper` uses the same command, so use a separate environment if both are needed.

Add Caliper to a project with uv. By default it checks `app/` and `tests/`.

```sh
uv add --dev caliper-lint
uv run caliper check
```

For a one-off check, pass the paths you want to scan.

```sh
uvx --from caliper-lint caliper check src tests
```

Or install with pip in an active virtual environment.

```sh
python -m pip install caliper-lint
caliper check
```

## Platform targets

| System | Architecture | Wheel target |
| --- | --- | --- |
| macOS 11 or later | Apple Silicon | `macosx_11_0_arm64` |
| Debian and Ubuntu | Intel or AMD 64-bit | `manylinux_2_28_x86_64` |
| Debian and Ubuntu | ARM64 | `manylinux_2_28_aarch64` |

Use Python 3.10+ and a recent pip or uv. A matching wheel installs the native
command without a Rust toolchain. On Linux the wheels require glibc 2.28 or
newer. Debian and Ubuntu share a wheel for each architecture. Alpine Linux
(musl), Intel Macs and Windows have no wheel in this release.

The parser targets Python 3.14 syntax regardless of the installer version.

## Try all six rules

From the repository root, enter the [order checkout example](https://github.com/ArakcheyevAlex/caliper/tree/main/examples).
Caliper reads thresholds from the working directory. The example uses lower limits
so that four short files demonstrate all six rules. No Python dependencies are needed.

```sh
cd examples
caliper check --no-color
```

```text
CAL001 Python files per directory (limit 2, found 1)
  3  app
CAL002 Lines per file (limit 11, found 1)
  13  app/schemas.py
CAL003 Lines per function (limit 7, found 1)
  8  app/services.py:4  total_cents
CAL004 Dataclass fields (limit 2, found 1)
  3  app/models.py:5  OrderLine
CAL005 Pydantic fields (limit 3, found 1)
  4  app/schemas.py:11  OrderReceipt
CAL006 Conditions in tests (limit 0, found 1)
  1  tests/test_orders.py:8  test_shipping
Total: 6 finding(s) in 4 file(s)
CAL001=1  CAL002=1  CAL003=1  CAL004=1  CAL005=1  CAL006=1
```

## Rules

Only values above a limit are reported.

| Code | Default limit | What counts |
| --- | ---: | --- |
| CAL001 | 10 | Selected Python files directly in a directory, including `__init__.py` |
| CAL002 | 600 | All lines, including blank lines and comments, even on syntax errors |
| CAL003 | 70 | Lines from `def` or `async def` through the last statement, excluding decorators |
| CAL004 | 6 | Own annotated dataclass fields except explicit `ClassVar` and `typing.ClassVar` |
| CAL005 | 10 | Unique inherited and own Pydantic data fields, excluding private names, `model_config` and class variables |
| CAL006 | 0 | Conditions per test, including `elif`, conditional expressions, comprehension filters and match guards |

CAL006 scans `test_*.py` and `*_test.py` for `test_*` functions and methods in
`Test*` classes. Nested definitions in a test count. Fixtures and decorators on the
test itself do not. Repeated line numbers mean multiple conditions on the same line.

## Configuration

Caliper reads only the working directory's `pyproject.toml`. All settings are optional.
Thresholds must be positive integers. These are the defaults:

```toml
[tool.caliper-lint]
paths = ["app", "tests"]
source-roots = ["."]
max-package-files = 10
max-file-lines = 600
max-function-lines = 70
max-dataclass-fields = 6
max-pydantic-fields = 10
```

For a src layout, set `source-roots = ["src"]` and `paths = ["src", "tests"]`.
Command-line paths replace `paths`. Missing default or configured paths are skipped.
Recursive selection skips symlinks, `__pycache__`, `.venv`, `venv`, `.git`, `mutants`
and `node_modules`. Use UTF-8 source files.

```sh
caliper check src tests
caliper check src/pkg/forms.py
```

Caliper follows explicit imports and re-exports to local bases, including when you
select a single file. Only selected files appear in the report. Unknown bases,
wildcard imports, dynamic class creation and runtime changes can lead to incomplete
counts. Multiple bases are visited depth-first, left to right. A child's declaration
wins, including a change to `ClassVar`. Caliper does not validate Python runtime semantics.

## CI

Run `uv run caliper check --strict --no-color src tests` after installing the dev dependencies.
In a Taskfile, forward optional arguments:

```yaml
tasks:
  debt:
    cmds:
      - uv run caliper check {{.CLI_ARGS}}
```

| Exit | Meaning |
| --- | --- |
| 0 | Report completed, including findings in normal mode |
| 1 | At least one finding with `--strict` |
| 2 | Invalid arguments, configuration or inaccessible explicit input |

Syntax errors are listed separately and do not by themselves fail strict mode.
Colors are limited to terminals. Set `NO_COLOR` or pass `--no-color` to disable them.

See [development instructions](https://github.com/ArakcheyevAlex/caliper/blob/main/CONTRIBUTING.md)
and the [changelog](https://github.com/ArakcheyevAlex/caliper/blob/main/CHANGELOG.md).

## License

Caliper is distributed under the [MIT License](https://github.com/ArakcheyevAlex/caliper/blob/main/LICENSE).
