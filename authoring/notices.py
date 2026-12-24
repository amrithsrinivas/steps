"""Refresh the Mac or browser dependency inventory from a locked and cached checkout."""
import argparse
import json
from pathlib import Path
from subprocess import check_output

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--web", action="store_true", help="write notices to the built web site")
web = parser.parse_args().web
target = "wasm32-unknown-unknown" if web else "aarch64-apple-darwin"
output = Path("dist/web" if web else "docs") / "third-party.txt"
metadata = json.loads(check_output([
    "cargo", "metadata", "--locked", "--offline", "--format-version", "1",
    "--filter-platform", target,
]))
packages = sorted((p for p in metadata["packages"] if p["source"]),
                  key=lambda p: (p["name"], p["version"]))
docs = {}
with output.open("w", encoding="utf-8") as dest:
    def emit(line):
        print(line, file=dest)
    emit(f"steps | Rust dependency inventory | {target}")
    fonts = "fonts" if web else "assets/fonts"
    emit(f"Includes build dependencies. See {fonts} for font notices.")
    emit("The numbered texts are package notices shipped in individual crate archives.")
    emit("A dash means no top-level notice was found. Review upstream terms before distribution.\n")
    for p in packages:
        ids = []
        path = Path(p["manifest_path"]).parent
        for file in sorted(path.iterdir()):
            if not file.is_file() or not file.name.lower().startswith(
                    ("license", "licence", "copying", "notice", "unlicense")):
                continue
            contents = file.read_text(encoding="utf-8", errors="replace").strip()
            contents = "\n".join(line.rstrip() for line in contents.splitlines())
            if contents:
                ids.append(str(docs.setdefault(contents, len(docs) + 1)))
        site = f"https://crates.io/crates/{p['name']}/{p['version']}"
        emit(f"{p['name']} {p['version']} | {p['license']} | {site} | {', '.join(ids) or '-'}")
    for body, number in docs.items():
        emit(f"\n----- {number} -----\n\n{body}")
