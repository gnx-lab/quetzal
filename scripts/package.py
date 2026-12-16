#!/usr/bin/env python3
"""Build or verify native Quetzal offline packages from local inputs."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parent.parent
MANIFESTS = ("apps/runtime/Cargo.toml", "apps/access/Cargo.toml")
VERSION = re.compile(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:-(?:beta|rc)(?:\.[1-9][0-9]*)?)?")


def version():
    values = [tomllib.loads((ROOT / manifest).read_text(encoding="utf-8"))["package"]["version"] for manifest in MANIFESTS]
    if len(set(values)) != 1 or not VERSION.fullmatch(values[0]):
        raise ValueError(f"expected matching release versions in both apps, got {values}")
    return values[0]


FUNGI_VERSION = "v0.8.1"
# Official enbop/fungi archives. The executables get their own digests below.
FUNGI_SHA256 = {
    "linux-arm64": "c94250a06a89065a495aff2c012ec76a814cfd21b6a57f50fc98baa93496f5bd",
    "linux-x86_64": "f7e314615184bee103ee015d581f09e4bb1e4871a6b565690ef04dfc0c5663a7",
    "macos-arm64": "267fdcdc7329b54dfcc8ef8c38e5bac83689fbe4d71eb25e179f30ec91e81be4",
    "windows-x86_64": "23954db95de1f2f6379645399c22db42eed653afaf142672ca4bba4d553c5ae7",
}
HOST_TEMPLATES = ("chrome", "chromium")


def host_files(template):
    return ("firecracker", "vmlinux", f"templates/{template}/rootfs.ext4", f"templates/{template}/template.json")


def digest(path):
    if path.is_symlink() or not path.is_file() or not path.stat().st_size:
        raise ValueError(f"expected nonempty regular file: {path}")
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()


def checksum(path):
    return f"{digest(path)}  {path.name}\n"


def host_inputs(directory):
    # Trust only the paths defined here, never a filename supplied by a manifest.
    expected = (directory / 'SHA256SUMS.txt').read_text(encoding='ascii').splitlines()
    templates = [t for t in HOST_TEMPLATES if (directory / f"templates/{t}/template.json").is_file()]
    if len(templates) != 1:
        raise ValueError("prepared host must contain exactly one chrome or chromium template")
    template, = templates
    actual = {name: digest(directory / name) for name in host_files(template)}
    if sorted(expected) != sorted(f'{sha}  {name}' for name, sha in actual.items()):
        raise ValueError('prepared host SHA-256 mismatch')
    spec = json.loads((directory / f"templates/{template}/template.json").read_text(encoding="utf-8"))
    if not isinstance(spec, dict) or spec.get("name") != template:
        raise ValueError(f"expected template.json name {template!r}")
    return {directory / name: sha for name, sha in actual.items()}


def prepare(target, work, access, upstream, host_dir):
    if digest(upstream) != FUNGI_SHA256[target]:
        raise ValueError(f'Fungi {FUNGI_VERSION} SHA-256 mismatch for {target}')
    suffix = '.exe' if target.startswith('windows-') else ''
    fungi = work / f'fungi{suffix}'
    with tarfile.open(upstream, 'r:gz') as archive:
        entries = [m for m in archive if m.name in (fungi.name, f'./{fungi.name}')]
        if len(entries) != 1 or not entries[0].isfile() or not entries[0].size:
            raise ValueError('invalid Fungi executable in upstream archive')
        with archive.extractfile(entries[0]) as src, fungi.open('xb') as dst:
            shutil.copyfileobj(src, dst)
    sums = work / 'SHA256SUMS.txt'
    sums.write_text(checksum(access) + checksum(fungi), encoding='ascii', newline='\n')
    notice = work / 'THIRD-PARTY.txt'
    notice.write_text(f'Fungi {FUNGI_VERSION}, Apache-2.0 (LICENSE-APACHE)\n'
                      f'https://github.com/enbop/fungi/releases/tag/{FUNGI_VERSION}\n'
                      f'Upstream SHA-256: {FUNGI_SHA256[target]}\n', encoding='ascii')
    files = {f'libexec/{p.name}': p for p in (access, fungi, sums)}
    files.update({name: ROOT / name for name in ('LICENSE-MIT', 'LICENSE-APACHE')})
    files[notice.name] = notice
    files["novnc.NOTICE.txt"] = ROOT / "apps/runtime/src/vendor/novnc.NOTICE.txt"
    if host_dir:
        inputs = host_inputs(host_dir)
        files.update({f'host/{p.name}': p for p in inputs})
        files['install.sh'] = ROOT / 'scripts/install.sh'
        manifest = work / 'host' / 'SHA256SUMS.txt'
        manifest.parent.mkdir()
        manifest.write_text(''.join(f'{sha}  {path.name}\n' for path, sha in inputs.items()),
                            encoding='ascii', newline='\n')
        files['host/SHA256SUMS.txt'] = manifest
    return files


def pack(output, files):
    if output.suffix == '.zip':
        with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as archive:
            for name, path in files.items():
                archive.write(path, name)
    else:
        with tarfile.open(output, 'x:gz', compresslevel=6) as archive:
            for name, path in files.items():
                with path.open('rb') as source:
                    entry = tarfile.TarInfo(name)
                    entry.size = path.stat().st_size
                    if name in ('gnxbox', 'install.sh', 'libexec/quetzal-access', 'libexec/fungi', 'host/firecracker'):
                        entry.mode = 0o755
                    archive.addfile(entry, source)


def smoke_package(archive, version):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        if archive.suffix == '.zip':
            with zipfile.ZipFile(archive) as contents:
                contents.extractall(root)
            binary = root / 'gnxbox.exe'
        else:
            with tarfile.open(archive) as contents:
                contents.extractall(root, filter='data')
            binary = root / 'gnxbox'
        for args, expected in (([], version), (['access'], version), (['fungi'], FUNGI_VERSION[1:])):
            actual = subprocess.check_output([binary, *args, '--version'], text=True).strip()
            if actual.split()[-1] != expected:
                raise ValueError(f'unexpected packaged version: {actual}')
        if (root / 'host').exists():
            subprocess.run([binary, 'verify-host-bundle', root / 'host'], check=True)
        helpers = root / 'libexec'
        sums = helpers / 'SHA256SUMS.txt'
        helper = helpers / ('quetzal-access' + binary.suffix)
        corrupt_sum = hashlib.sha256(b'corrupt').hexdigest()
        helper.write_bytes(b'corrupt')
        command = [binary, 'access', '--version']
        for filename in (helper.name, sums.name):
            rejected = subprocess.run(command, capture_output=True, text=True)
            if not rejected.returncode or 'SHA-256 mismatch:' not in rejected.stderr or filename not in rejected.stderr:
                raise ValueError(f'package did not reject modified {filename}: {rejected.stderr}')
            if filename == helper.name:
                entries = sums.read_text(encoding='ascii').splitlines()
                entries[0] = f'{corrupt_sum}  {helper.name}'
                sums.write_text('\n'.join(entries) + '\n', encoding='ascii', newline='\n')


def compile_binary(name, package, suffix, env=None):
    target = ROOT / "target/package" / name
    subprocess.run([
        "cargo", "build", "--locked", "--offline", "--release", *package,
        "--target-dir", target,
    ], cwd=ROOT, env=env, check=True)
    return target / "release" / (name + suffix)


def package_name(tag, target):
    ext = "zip" if target.startswith("windows-") else "tar.gz"
    return f"gnxbox-{tag}-{target}.{ext}"


def build(target, fungi, output, host_dir):
    system = {"darwin": "macos", "win32": "windows", "linux": "linux"}.get(sys.platform)
    arch = {"amd64": "x86_64", "aarch64": "arm64"}.get(platform.machine().lower(), platform.machine().lower())
    if target != f"{system}-{arch}":
        raise ValueError(f"expected a native {target} runner, got {system}-{arch}")
    if (target == "linux-x86_64") != (host_dir is not None):
        raise ValueError("--host-dir is required exactly for linux-x86_64")
    output.mkdir(parents=True, exist_ok=True)
    number = version()
    name = package_name(f"v{number}", target)
    suffix = ".exe" if system == "windows" else ""
    destination = output / name
    sidecar = output / (name + ".sha256")
    if destination.exists() or sidecar.exists():
        raise ValueError(f"refusing to overwrite {name} or its checksum")
    access = compile_binary("quetzal-access", ("--manifest-path", MANIFESTS[1]), suffix)
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        work = Path(tmp)
        files = prepare(target, work, access, fungi, host_dir)
        env = dict(os.environ, GNXBOX_HELPERS_SHA256=digest(files["libexec/SHA256SUMS.txt"]))
        env.pop("GNXBOX_HOST_SHA256", None)
        if host_dir:
            env["GNXBOX_HOST_SHA256"] = digest(files["host/SHA256SUMS.txt"])
        binary = compile_binary("gnxbox", ("-p", "gnxbox"), suffix, env)
        files[binary.name] = binary
        archive = work / name
        pack(archive, files)
        smoke_package(archive, number)
        sums = work / sidecar.name
        sums.write_text(checksum(archive), encoding="ascii", newline="\n")
        archive.rename(destination)
        sums.rename(sidecar)


def verify(output, target):
    tag = f"v{version()}"
    expected = {package_name(tag, target) for target in ((target,) if target else FUNGI_SHA256)}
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
    sums = "".join(lines).encode("ascii")
    if manifest.exists():
        if manifest.read_bytes() != sums:
            raise ValueError(f"SHA-256 manifest mismatch: {manifest}")
    else:
        manifest.write_bytes(sums)
    print(f"Verified {len(expected)} package(s) in {output}")


def smoke_host(binary):
    with tempfile.TemporaryDirectory() as temporary:
        work = Path(temporary)
        prepared = work / "prepared"
        files = host_files("chromium")
        for name in files:
            path = prepared / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b'{"name":"chromium"}' if path.name == "template.json" else name.encode())
        manifest = prepared / "SHA256SUMS.txt"
        manifest.write_text("".join(f"{digest(prepared / name)}  {name}\n" for name in files))

        archive = work / "host.tar.gz"
        inputs = host_inputs(prepared)
        sums = work / "SHA256SUMS.txt"
        sums.write_text("".join(f"{sha}  {path.name}\n" for path, sha in inputs.items()))
        pack(archive, {"host/SHA256SUMS.txt": sums, **{f"host/{p.name}": p for p in inputs}})
        extracted = work / "unpacked"
        with tarfile.open(archive, "r:gz") as contents:
            contents.extractall(extracted, filter="data")
        check = [binary, "verify-host-bundle", extracted / "host"]
        subprocess.run(check, check=True)

        (extracted / "host/vmlinux").write_bytes(b"corrupt")
        rejected = subprocess.run(check, capture_output=True, text=True)
        if not rejected.returncode or "SHA-256 mismatch" not in rejected.stderr:
            raise ValueError("runtime accepted a modified kernel")

        (prepared / "vmlinux").write_bytes(b"corrupt")
        try:
            host_inputs(prepared)
        except ValueError as error:
            if "prepared host SHA-256 mismatch" not in str(error):
                raise
        else:
            raise AssertionError("build accepted a modified kernel")

        try:
            prepare("windows-x86_64", work, binary, archive, None)
        except ValueError as error:
            if "Fungi " not in str(error) or "SHA-256 mismatch" not in str(error):
                raise
        else:
            raise AssertionError("build accepted an unverified Fungi archive")
        print("Offline packaging: verified host bundle, corrupt kernel and Fungi inputs rejected")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("version", help="print the shared Cargo version")
    assemble = commands.add_parser("build", help="build one native package without network access")
    assemble.add_argument("platform", choices=FUNGI_SHA256)
    assemble.add_argument("fungi_archive", type=Path)
    assemble.add_argument("output", type=Path)
    assemble.add_argument("--host-dir", type=Path, help="prepared KVM payload (Linux x86_64 only)")
    validate = commands.add_parser("verify", help="verify packages and their checksums")
    validate.add_argument("output", type=Path)
    validate.add_argument("--platform", choices=FUNGI_SHA256, help="verify one platform instead of all four")
    commands.add_parser("smoke", help="exercise bundle verification with small local inputs").add_argument("binary", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "version":
            print(version())
        elif args.command == "build":
            build(args.platform, args.fungi_archive, args.output, args.host_dir)
        elif args.command == "verify":
            verify(args.output, args.platform)
        else:
            smoke_host(args.binary.resolve(strict=True))
    except (OSError, ValueError, tarfile.TarError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        parser.exit(1, f"package: {error}\n")


if __name__ == "__main__":
    main()
