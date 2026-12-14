"""Read the version shared by the two release packages."""

from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parent.parent
MANIFESTS = ("apps/browser-host/Cargo.toml", "apps/service-access/Cargo.toml")
VERSION = re.compile(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:-(?:beta|rc)(?:\.[1-9][0-9]*)?)?")


def version(root):
    values = [tomllib.loads((root / manifest).read_text(encoding="utf-8"))["package"]["version"] for manifest in MANIFESTS]
    if len(set(values)) != 1 or not VERSION.fullmatch(values[0]):
        raise ValueError(f"expected matching release versions in both apps, got {values}")
    return values[0]
