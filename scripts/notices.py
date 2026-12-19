"""Collect notices for the normal macOS ARM dependency graph, offline after a build."""
import json
import subprocess
from pathlib import Path

TARGET = "aarch64-apple-darwin"
ROOT = Path(__file__).resolve().parents[1]


def cargo(*args):
    return subprocess.check_output(
        ["cargo", *args, "--offline", "--locked"], text=True, cwd=ROOT
    )


def inputs(package):
    name = package["name"]
    source = Path(package["manifest_path"]).parent
    paths = sorted(f for f in source.iterdir() if f.is_file()
                   and f.name.lower().startswith(("licen", "copying", "notice", "unlicen")))
    if paths:
        return [f.read_text(encoding="utf-8-sig") for f in paths]
    # Some workspace crates ship the license only at the repository root.
    upstream = ROOT / "licenses" / f"{name}.txt"
    if upstream.exists():
        return [upstream.read_text()]
    if "Apache-2.0" in package["license"] and " AND " not in package["license"]:
        return [apache]
    if name in ("block", "seahash") and package["license"] == "MIT":
        # No separate text in the crate. Retain the published author attribution.
        author = package["authors"][0].split(" <")[0]
        body = (ROOT / "LICENSE").read_text().split("Permission is hereby")[1]
        return [f"MIT License\n\nCopyright (c) {author}\n\nPermission is hereby{body}"]
    raise ValueError(f"Review missing notices for {name}")


tree = cargo("tree", "--target", TARGET, "--edges", "normal", "--prefix", "none", "--format", "{p}")
keys = {tuple(row.split()[:2]) for row in tree.splitlines()}
packages = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", TARGET))["packages"]
deps = [p for p in packages if (p["name"], "v"+p["version"]) in keys and p["name"] != "lhard"]
assert len(deps) + 1 == len(keys)
apache = next((Path(p["manifest_path"]).parent / "LICENSE-APACHE").read_text()
              for p in deps if p["name"] == "gpui")
texts = {}
manifest = [
    "LHard | Third-party notices | " + TARGET,
    "Includes the Cargo normal dependency tree, including some compile-time tools.",
    "License expressions are from crate metadata. Changes to local forks are documented in vendor/README.md.",
    "Modified sources: https://github.com/AuraStill/LHard/tree/v" + next(p['version'] for p in packages if p['name']=='lhard') + "/vendor",
    "Original upstream archives, including option-ext (MPL 2.0), can be obtained at the URLs below.",
    "Upstream checksums are in Cargo.lock or vendor/README.md. Identical license texts are printed once.",
    "",
]
for p in sorted(deps, key=lambda p: (p["name"], p["version"])):
    refs = []
    for text in inputs(p):
        text = "\n".join(line.rstrip() for line in text.strip().splitlines())
        assert text
        refs.append(str(texts.setdefault(text, len(texts)+1)))
    name, version = p["name"], p["version"]
    if p["source"] is None:
        assert Path(p["manifest_path"]).parent == ROOT / "vendor" / name
        manifest.append(f"Modified for LHard | vendor/{name}")
    manifest.append(f"{name} {version} | {p['license']} | [{', '.join(refs)}]")
    manifest.append(f"https://static.crates.io/crates/{name}/{name}-{version}.crate")
for text, ref in texts.items():
    manifest.extend(["", f"===== [{ref}] =====", "", text])
(ROOT / "THIRD_PARTY_NOTICES.txt").write_text("\n".join(manifest)+"\n")
print(f"Collected {len(deps)} crates, {len(texts)} distinct texts")
