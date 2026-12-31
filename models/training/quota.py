"""Mesure le stockage d'artefacts du dépôt et s'arrête avant le quota gratuit de 500 Mo."""
import json
import os
import subprocess

LIMIT_MB = 400
pages = subprocess.run(["gh", "api", "--paginate", f"repos/{os.environ['GITHUB_REPOSITORY']}/actions/artifacts?per_page=100",
                        "--jq", ".artifacts[] | {size_in_bytes, expired}"], check=True, capture_output=True, text=True).stdout
used = sum(a["size_in_bytes"] for a in map(json.loads, pages.splitlines()) if not a["expired"]) / 1e6
print(f"Artefacts conservés : {used:.1f} Mo ; arrêt prévu à {LIMIT_MB} Mo ; quota gratuit : 500 Mo")
if used > LIMIT_MB:
    raise SystemExit("Trop d'artefacts : en supprimer avant de continuer.")
