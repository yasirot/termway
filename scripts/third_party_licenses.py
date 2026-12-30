#!/usr/bin/env python3
"""Prints the license texts of the crates linked into termway for a target.

usage: third_party_licenses.py TARGET
"""
import json
import pathlib
import subprocess
import sys

PREFIXES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")


def cargo(*args):
    return subprocess.run(["cargo", *args, "--locked"], check=True, stdout=subprocess.PIPE, text=True).stdout


def main():
    target = sys.argv[1]
    tree = cargo("tree", "--edges", "normal,no-proc-macro", "--target", target, "--prefix", "none", "--format", "{p}")
    linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))
    crates, texts = [], {}
    for p in sorted(metadata["packages"], key=lambda p: p["name"]):
        label = f"{p['name']} {p['version']}"
        if p["name"] == "termway" or (p["name"], f"v{p['version']}") not in linked:
            continue
        root = pathlib.Path(p["manifest_path"]).parent
        files = sorted(f for f in root.iterdir() if f.is_file() and f.name.upper().startswith(PREFIXES))
        if not files:
            sys.exit(f"{label}: no license file in {root}")
        crates.append(f"{label} ({p['license']}) {p['repository'] or ''}".rstrip())
        for f in files:
            texts.setdefault(f.read_text(encoding="utf-8").strip(), []).append(f"{label}: {f.name}")
    print("termway is linked with the Rust standard library (MIT OR Apache-2.0,")
    print("https://github.com/rust-lang/rust) and these crates:\n")
    print("\n".join(f"- {c}" for c in crates))
    for text, users in texts.items():
        print("\n" + "=" * 78)
        print("\n".join(users))
        print("=" * 78 + "\n")
        print(text)


if __name__ == "__main__":
    main()
