#!/usr/bin/env python3
"""Assemble Quetzal bundles from prepared local inputs. Never fetches anything."""

import argparse
import hashlib
import io
from pathlib import Path
import tarfile


REPO = Path(__file__).resolve().parent.parent
FUNGI_VERSION = "v0.8.1"
# Digests from the v0.8.1 release on github.com/enbop/fungi.
FUNGI_SHA256 = {
    "linux-aarch64": "c94250a06a89065a495aff2c012ec76a814cfd21b6a57f50fc98baa93496f5bd",
    "linux-x86_64": "f7e314615184bee103ee015d581f09e4bb1e4871a6b565690ef04dfc0c5663a7",
    "macos-aarch64": "267fdcdc7329b54dfcc8ef8c38e5bac83689fbe4d71eb25e179f30ec91e81be4",
    "macos-x86_64": "0eb89afdede06e613ab9001e38fad38838042efb1251cd688ea5080f56355ef0",
    "windows-x86_64": "23954db95de1f2f6379645399c22db42eed653afaf142672ca4bba4d553c5ae7",
}


def digest(path):
    if path.is_symlink() or not path.is_file() or not path.stat().st_size:
        raise ValueError(f"expected a nonempty regular file: {path}")
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def add(archive, name, source, size, mode=0o644):
    entry = tarfile.TarInfo(name)
    entry.size = size
    entry.mode = mode
    archive.addfile(entry, source)


def add_path(archive, name, source, mode=0o644):
    if source.is_symlink() or not source.is_file() or not source.stat().st_size:
        raise ValueError(f"expected a nonempty regular file: {source}")
    with source.open("rb") as stream:
        add(archive, name, stream, source.stat().st_size, mode)


def add_text(archive, name, content):
    content = content.encode("utf-8")
    add(archive, name, io.BytesIO(content), len(content))


def package_host(archive, args):
    paths = {
        "firecracker": args.firecracker,
        "vmlinux": args.kernel,
        "rootfs.ext4": args.rootfs,
        "template.json": args.template,
    }
    sums = "".join(f"{digest(path)}  {name}\n" for name, path in paths.items())
    add_path(archive, "gnxbox", args.binary, 0o755)
    add_path(archive, "OFFLINE.md", REPO / "apps/browser-host/README.md")
    for name, path in paths.items():
        add_path(archive, f"host/{name}", path, 0o755 if name == "firecracker" else 0o644)
    add_text(archive, "host/SHA256SUMS.txt", sums)


def package_access(archive, args):
    actual = digest(args.fungi_archive)
    if actual != FUNGI_SHA256[args.platform]:
        raise ValueError(f"Fungi {FUNGI_VERSION} SHA-256 mismatch for {args.platform}: {actual}")
    suffix = ".exe" if args.platform.startswith("windows-") else ""
    with tarfile.open(args.fungi_archive, "r:gz") as upstream:
        fungi = [member for member in upstream if member.name in (f"fungi{suffix}", f"./fungi{suffix}")]
        if len(fungi) != 1 or not fungi[0].isfile() or not fungi[0].size:
            raise ValueError("official Fungi archive does not contain the expected executable")
        with upstream.extractfile(fungi[0]) as stream:
            add(archive, f"fungi{suffix}", stream, fungi[0].size, 0o755)
    add_path(archive, f"quetzal-access{suffix}", args.binary, 0o755)
    add_path(archive, "ACCESS.md", REPO / "apps/service-access/README.md")
    add_text(archive, "THIRD-PARTY.txt", f"Fungi {FUNGI_VERSION} ({args.platform}), Apache-2.0 (see LICENSE-APACHE)\nhttps://github.com/enbop/fungi/releases/tag/{FUNGI_VERSION}\nUpstream archive SHA-256: {actual}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="kind", required=True)
    host = commands.add_parser("host", help="package a prepared Linux x86_64 KVM host payload")
    access = commands.add_parser("access", help="package the cross-platform access CLI with official Fungi")
    for command in (host, access):
        command.add_argument("--output", type=Path, required=True)
        command.add_argument("--binary", type=Path, required=True, help="prebuilt Quetzal executable")
    for name in ("firecracker", "kernel", "rootfs"):
        host.add_argument(f"--{name}", type=Path, required=True)
    host.add_argument("--template", type=Path, default=REPO / "apps/browser-host/templates/chrome/template.json")
    access.add_argument("--fungi-archive", type=Path, required=True)
    access.add_argument("--platform", choices=FUNGI_SHA256, required=True)
    args = parser.parse_args()

    checksum = args.output.with_name(args.output.name + ".sha256")
    created_archive = created_sum = False
    try:
        if not args.output.name.endswith(".tar.gz"):
            raise ValueError("--output must end in .tar.gz")
        if checksum.exists():
            raise ValueError(f"refusing to overwrite {checksum}")
        with args.output.open("xb") as output:
            created_archive = True
            with tarfile.open(fileobj=output, mode="w:gz") as archive:
                (package_host if args.kind == "host" else package_access)(archive, args)
                for license in ("LICENSE-MIT", "LICENSE-APACHE"):
                    add_path(archive, license, REPO / license)
        with checksum.open("x", encoding="ascii", newline="\n") as output:
            created_sum = True
            output.write(f"{digest(args.output)}  {args.output.name}\n")
    except (OSError, tarfile.TarError, ValueError) as error:
        if created_sum:
            checksum.unlink()
        if created_archive:
            args.output.unlink()
        parser.exit(1, f"packaging failed: {error}\n")
    print(args.output)
    print(checksum)


if __name__ == "__main__":
    main()
