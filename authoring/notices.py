"""Refresh the Mac dependency inventory from a locked and cached checkout."""
import json
from pathlib import Path
from subprocess import check_output

metadata = json.loads(check_output([
    "cargo", "metadata", "--locked", "--offline", "--format-version", "1",
    "--filter-platform", "aarch64-apple-darwin",
]))
packages = sorted((p for p in metadata["packages"] if p["source"]),
                  key=lambda p: (p["name"], p["version"]))
docs = {}
with Path("docs/third-party.txt").open("w", encoding="utf-8") as dest:
    def emit(line):
        print(line, file=dest)
    emit("steps | Rust dependency inventory | aarch64-apple-darwin")
    emit("Includes build dependencies. See assets/fonts for font notices.")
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
