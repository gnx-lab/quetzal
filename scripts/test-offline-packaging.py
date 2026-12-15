#!/usr/bin/env python3
"""Smoke test: offline host bundle compatibility and corrupt input rejection."""

from pathlib import Path
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

from offline import HOST_FILES, digest, host_inputs, pack, prepare


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    with TemporaryDirectory() as temporary:
        work = Path(temporary)
        prepared = work / "prepared"
        for name in HOST_FILES:
            path = prepared / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(name.encode())
        manifest = prepared / "SHA256SUMS.txt"
        manifest.write_text("".join(f"{digest(prepared / name)}  {name}\n" for name in HOST_FILES))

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
        assert rejected.returncode != 0 and "SHA-256 mismatch" in rejected.stderr, rejected

        (prepared / "vmlinux").write_bytes(b"corrupt")
        try:
            host_inputs(prepared)
        except ValueError as error:
            assert "prepared host SHA-256 mismatch" in str(error), error
        else:
            raise AssertionError("build accepted a modified kernel")

        try:
            prepare("windows-x86_64", work, binary, archive, None)
        except ValueError as error:
            assert "Fungi v0.8.1 SHA-256 mismatch" in str(error), error
        else:
            raise AssertionError("build accepted an unverified Fungi archive")
        print("Offline packaging: verified host bundle, corrupt kernel and Fungi inputs rejected")


if __name__ == "__main__":
    main()
