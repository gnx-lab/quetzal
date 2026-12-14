#!/usr/bin/env python3
"""Portable checks, release builds and integrity gates; no Git or CI credentials."""

import argparse
import hashlib
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
import zipfile

from release_version import ROOT, version

PLATFORMS = ("linux-x86_64", "linux-arm64", "macos-arm64", "windows-x86_64")
ACCESS = ROOT / "apps/service-access/Cargo.toml"


def run(*command, cwd=ROOT):
    subprocess.run(command, cwd=cwd, check=True)


def python(script, *args):
    run(sys.executable, ROOT / "scripts" / script, *args)


def rust(command, app, mode=()):
    target = ROOT / "target/ci" / app
    package = ("-p", app) if app == "gnxbox" else ("--manifest-path", ACCESS)
    run("cargo", command, "--locked", *package, "--target-dir", target, *mode)
    return target


def check():
    rust("clippy", "gnxbox", ("--all-targets", "--", "-D", "warnings"))
    rust("test", "gnxbox")
    host = rust("build", "gnxbox") / "debug" / ("gnxbox.exe" if sys.platform == "win32" else "gnxbox")
    python("test-offline-packaging.py", host)
    rust("test", "quetzal-access")
    run("go", "vet", "./...", cwd=ROOT / "sdk/go")
    run("go", "test", "-race", "./...", cwd=ROOT / "sdk/go")
    run(sys.executable, "-m", "compileall", "-q", "sdk/python")
    run(sys.executable, "-c", "import sys; sys.path.insert(0, 'sdk/python'); from gnxbox import GnxboxClient; assert GnxboxClient('http://127.0.0.1:18085', 'tok').session('demo').name == 'demo'")
    for script in ("scripts/install.sh", "scripts/setup.sh", "apps/browser-host/templates/chrome/build.sh"):
        run("bash", "-n", script)


def names(tag, target):
    ext = "zip" if target.startswith("windows-") else "tar.gz"
    return f"gnxbox-{tag}-{target}.{ext}", f"quetzal-access-{tag}-{target}.tar.gz"


def checksum(path):
    with path.open("rb") as stream:
        return f"{hashlib.file_digest(stream, 'sha256').hexdigest()}  {path.name}\n"


def release(target, fungi, output):
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}.get(sys.platform)
    arch = {"amd64": "x86_64", "aarch64": "arm64"}.get(platform.machine().lower(), platform.machine().lower())
    if target != f"{system}-{arch}":
        raise ValueError(f"expected a native {target} runner, got {system}-{arch}")
    output.mkdir(parents=True, exist_ok=True)
    tag = f"v{version(ROOT)}"
    host_name, access_name = names(tag, target)
    suffix = ".exe" if system == "windows" else ""
    binaries = {}
    for app in ("gnxbox", "quetzal-access"):
        rust("test", app, ("--release",))
        binary = rust("build", app, ("--release",)) / "release" / (app + suffix)
        actual = subprocess.check_output([binary, "--version"], text=True).strip()
        if actual != f"{app} {tag[1:]}":
            raise ValueError(f"unexpected binary version: {actual}")
        binaries[app] = binary
    host = output / host_name
    files = [binaries["gnxbox"], ROOT / "LICENSE-MIT", ROOT / "LICENSE-APACHE"]
    if suffix:
        with zipfile.ZipFile(host, "x", zipfile.ZIP_DEFLATED) as archive:
            for path in files:
                archive.write(path, path.name)
    else:
        with host.open("xb") as stream, tarfile.open(fileobj=stream, mode="w:gz") as archive:
            for path in files:
                archive.add(path, arcname=path.name)
    with (output / (host.name + ".sha256")).open("x", encoding="ascii", newline="\n") as sums:
        sums.write(checksum(host))
    python("package-offline.py", "access", "--platform", target.replace("arm64", "aarch64"),
           "--binary", binaries["quetzal-access"], "--fungi-archive", fungi, "--output", output / access_name)


def verify(output):
    expected = {name for target in PLATFORMS for name in names(f"v{version(ROOT)}", target)}
    manifest = output / "SHA256SUMS.txt"
    files = {entry.name for entry in output.iterdir() if entry.name != manifest.name}
    required = expected | {item + ".sha256" for item in expected}
    if files != required:
        raise ValueError(f"missing: {sorted(required - files)}; unexpected: {sorted(files - required)}")
    lines = []
    for name in sorted(expected):
        line = checksum(output / name)
        if (output / (name + ".sha256")).read_text(encoding="ascii") != line:
            raise ValueError(f"SHA-256 mismatch for {name}")
        lines.append(line)
    with manifest.open("w", encoding="ascii", newline="\n") as stream:
        stream.writelines(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    tasks = parser.add_subparsers(dest="task", required=True)
    tasks.add_parser("check")
    build = tasks.add_parser("release")
    build.add_argument("platform", choices=PLATFORMS)
    build.add_argument("fungi_archive", type=Path)
    build.add_argument("output", type=Path)
    tasks.add_parser("verify").add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        if args.task == "check":
            check()
        elif args.task == "release":
            release(args.platform, args.fungi_archive.resolve(), args.output.resolve())
        else:
            verify(args.output)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"CI: {error}\n")


if __name__ == "__main__":
    main()
