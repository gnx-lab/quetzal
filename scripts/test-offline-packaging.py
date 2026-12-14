#!/usr/bin/env python3
"""Smoke test: offline host bundle compatibility and corrupt input rejection."""

import hashlib
from pathlib import Path
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    packager = Path(__file__).with_name("package-offline.py")
    with TemporaryDirectory() as temporary:
        work = Path(temporary)
        for name in ("firecracker", "vmlinux", "rootfs.ext4"):
            (work / name).write_bytes(name.encode())
        archive = work / "host.tar.gz"
        subprocess.run(
            [sys.executable, packager, "host", "--output", archive, "--binary", binary,
             "--firecracker", work / "firecracker", "--kernel", work / "vmlinux",
             "--rootfs", work / "rootfs.ext4"],
            check=True,
        )
        expected = archive.with_suffix(".gz.sha256").read_text().split()[0]
        with archive.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == expected
        extracted = work / "unpacked"
        with tarfile.open(archive, "r:gz") as contents:
            contents.extractall(extracted, filter="data")
        check = [binary, "verify-host-bundle", extracted / "host"]
        subprocess.run(check, check=True)
        (extracted / "host/vmlinux").write_bytes(b"corrupt")
        rejected = subprocess.run(check, capture_output=True, text=True)
        assert rejected.returncode != 0 and "SHA-256 mismatch" in rejected.stderr, rejected
        invalid = work / "invalid-access.tar.gz"
        rejected = subprocess.run(
            [sys.executable, packager, "access", "--output", invalid, "--binary", binary,
             "--platform", "windows-x86_64", "--fungi-archive", archive],
            capture_output=True, text=True,
        )
        assert rejected.returncode != 0 and "SHA-256 mismatch" in rejected.stderr, rejected
        assert not invalid.exists() and not invalid.with_suffix(".gz.sha256").exists()
        print("Offline packaging: verified host bundle, corrupt host and Fungi inputs rejected")


if __name__ == "__main__":
    main()
