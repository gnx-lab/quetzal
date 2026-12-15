#!/usr/bin/env python3
"""Portable checks, release builds and integrity gates; no Git or CI credentials."""

import argparse
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

from offline import checksum, digest, pack, prepare, smoke

from release_version import ROOT, version

PLATFORMS = ("linux-x86_64", "linux-arm64", "macos-arm64", "windows-x86_64")
ACCESS = ROOT / "apps/service-access/Cargo.toml"


def run(*command, cwd=ROOT, env=None):
    subprocess.run(command, cwd=cwd, env=env, check=True)


def python(script, *args):
    run(sys.executable, ROOT / "scripts" / script, *args)


def rust(command, app, mode=(), env=None):
    target = ROOT / "target/ci" / app
    package = ("-p", app) if app == "gnxbox" else ("--manifest-path", ACCESS)
    run("cargo", command, "--locked", *package, "--target-dir", target, *mode, env=env)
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
    for script in ("scripts/install.sh", "scripts/prepare-host.sh", "apps/browser-host/templates/chrome/build.sh"):
        run("bash", "-n", script)


def package_name(tag, target):
    ext = "zip" if target.startswith("windows-") else "tar.gz"
    return f"gnxbox-{tag}-{target}.{ext}"


def release(target, fungi, output, host_dir):
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}.get(sys.platform)
    arch = {"amd64": "x86_64", "aarch64": "arm64"}.get(platform.machine().lower(), platform.machine().lower())
    if target != f"{system}-{arch}":
        raise ValueError(f"expected a native {target} runner, got {system}-{arch}")
    output.mkdir(parents=True, exist_ok=True)
    number = version(ROOT)
    name = package_name(f"v{number}", target)
    suffix = ".exe" if system == "windows" else ""
    destination = output / name
    sidecar = output / (name + ".sha256")
    if destination.exists() or sidecar.exists():
        raise ValueError(f"refusing to overwrite {name} or its checksum")
    for app in ("gnxbox", "quetzal-access"):
        rust("test", app, ("--release",))
    access = rust("build", "quetzal-access", ("--release",)) / "release" / f"quetzal-access{suffix}"
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        work = Path(tmp)
        files = prepare(target, work, access, fungi, host_dir)
        env = dict(os.environ, GNXBOX_HELPERS_SHA256=digest(files["libexec/SHA256SUMS.txt"]))
        env.pop("GNXBOX_HOST_SHA256", None)
        if host_dir:
            env["GNXBOX_HOST_SHA256"] = digest(files["host/SHA256SUMS.txt"])
        binary = rust("build", "gnxbox", ("--release",), env=env) / "release" / f"gnxbox{suffix}"
        files[binary.name] = binary
        archive = work / name
        pack(archive, files)
        smoke(archive, number)
        sums = work / sidecar.name
        sums.write_text(checksum(archive), encoding="ascii", newline="\n")
        archive.rename(destination)
        sums.rename(sidecar)


def verify(output):
    tag = f"v{version(ROOT)}"
    expected = {package_name(tag, target) for target in PLATFORMS}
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
    build.add_argument("--host-dir", type=Path, help="prepared KVM assets (Linux x86_64 only)")
    tasks.add_parser("verify").add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        if args.task == "check":
            check()
        elif args.task == "release":
            release(args.platform, args.fungi_archive.resolve(), args.output.resolve(), args.host_dir)
        else:
            verify(args.output)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"CI: {error}\n")


if __name__ == "__main__":
    main()
