"""Assemble one native gnxbox archive from local inputs. No network access."""

import hashlib
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import zipfile

from release_version import ROOT

FUNGI_VERSION = "v0.8.1"
# Official enbop/fungi archives. The executables get their own digests below.
FUNGI_SHA256 = {
    "linux-arm64": "c94250a06a89065a495aff2c012ec76a814cfd21b6a57f50fc98baa93496f5bd",
    "linux-x86_64": "f7e314615184bee103ee015d581f09e4bb1e4871a6b565690ef04dfc0c5663a7",
    "macos-arm64": "267fdcdc7329b54dfcc8ef8c38e5bac83689fbe4d71eb25e179f30ec91e81be4",
    "windows-x86_64": "23954db95de1f2f6379645399c22db42eed653afaf142672ca4bba4d553c5ae7",
}
HOST_FILES = ('firecracker', 'vmlinux', 'templates/chrome/rootfs.ext4', 'templates/chrome/template.json')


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
    actual = {name: digest(directory / name) for name in HOST_FILES}
    if sorted(expected) != sorted(f'{sha}  {name}' for name, sha in actual.items()):
        raise ValueError('prepared host SHA-256 mismatch')
    return {directory / name: sha for name, sha in actual.items()}


def prepare(target, work, access, upstream, host_dir):
    if (target == 'linux-x86_64') != (host_dir is not None):
        raise ValueError('--host-dir is required exactly for linux-x86_64')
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


def smoke(archive, version):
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
