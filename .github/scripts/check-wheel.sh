#!/usr/bin/env bash
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -m venv "$work/venv"
source "$work/venv/bin/activate"
python -m pip install --no-index --only-binary=:all: dist/*.whl
cp -R examples "$work/"
sed -n '/^```text$/,/^```$/p' README.md | sed '1d;$d' > "$work/expected"
cd "$work/examples"
caliper --version
caliper check --no-color > ../actual
diff -u ../expected ../actual
status=0
caliper check --strict --no-color > ../strict || status=$?
test "$status" -eq 1
diff -u ../expected ../strict
