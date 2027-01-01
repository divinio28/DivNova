#!/usr/bin/env python3
"""Fails when the documentation points to something that does not exist, or forgets a crate."""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
errors = []
required = ["README.md", "CHANGELOG.md", "PROGRESS.md", "CONTRIBUTING.md", *(f"docs/{n}.md" for n in
            ["ROADMAP", "ARCHITECTURE", "MODEL", "TRAINING", "TESTING", "PRIVACY", "DEPENDENCIES"])]
errors += [f"{name} is missing" for name in required if not (root / name).exists()]
pages = [p for p in root.rglob("*.md") if not {"build", "target", "node_modules", ".gradle", "raw"} & set(p.relative_to(root).parts)]


def anchors(page):
    titles = re.findall(r"^#+ (.+)$", page.read_text(encoding="utf-8"), re.M)
    return {re.sub(r"[^\w\- ]", "", t.lower()).replace(" ", "-") for t in titles}


for page in pages:
    text = re.sub(r"```.*?```", "", page.read_text(encoding="utf-8"), flags=re.S)
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"[a-z]+:", link):
            continue
        path, _, anchor = link.partition("#")
        target = (page.parent / path).resolve() if path else page
        if not target.exists():
            errors.append(f"{page.relative_to(root)}: broken link {link}")
        elif anchor and target.suffix == ".md" and anchor not in anchors(target):
            errors.append(f"{page.relative_to(root)}: unknown section {link}")

readme = (root / "README.md").read_text(encoding="utf-8")
errors += [f"README.md: section « {title} » is missing" for title in ["## Français", "## English"] if title not in readme]
for example, crate in re.findall(r"--example (\w+) -p ([\w-]+)", readme):
    if not (root / "rust" / crate / "examples" / f"{example}.rs").exists():
        errors.append(f"README.md: example {example} of {crate} does not exist")
for script in re.findall(r"scripts/[\w.-]+", readme):
    if not (root / script).exists():
        errors.append(f"README.md: {script} does not exist")
architecture = (root / "docs/ARCHITECTURE.md").read_text(encoding="utf-8")
crates = re.search(r"members = \[(.*?)\]", (root / "rust/Cargo.toml").read_text(), re.S).group(1)
errors += [f"docs/ARCHITECTURE.md forgets {c}" for c in re.findall(r'"([\w-]+)"', crates) if f"`{c}`" not in architecture]
print("\n".join(errors) or f"{len(pages)} pages checked, no broken link")
sys.exit(bool(errors))
