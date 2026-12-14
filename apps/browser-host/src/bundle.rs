#[cfg(any(target_os = "linux", test))]
use std::fs;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;

use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};

const FILES: [&str; 4] = ["firecracker", "vmlinux", "rootfs.ext4", "template.json"];
const MANIFEST: &str = "SHA256SUMS.txt";

pub struct HostBundle {
    #[cfg(target_os = "linux")]
    files: Vec<(PathBuf, String)>,
}

impl HostBundle {
    pub fn verify(dir: &Path) -> Result<Self> {
        let manifest = dir.join(MANIFEST);
        let mut raw = String::new();
        regular_file(&manifest)?
            .take(4097)
            .read_to_string(&mut raw)?;
        ensure!(raw.len() <= 4096, "host bundle checksum list is too large");
        let sums = parse_sums(&raw)?;
        for (name, sum) in FILES.iter().zip(&sums) {
            let path = dir.join(name);
            ensure!(
                digest(&path)? == *sum,
                "SHA-256 mismatch: {}",
                path.display()
            );
        }
        Ok(Self {
            #[cfg(target_os = "linux")]
            files: FILES
                .iter()
                .zip(sums)
                .map(|(name, sum)| (dir.join(name), sum))
                .collect(),
        })
    }

    #[cfg(target_os = "linux")]
    pub fn install(&self, base: &Path) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;

        let destinations = [
            base.join("firecracker"),
            base.join("vmlinux"),
            base.join("templates/chrome/rootfs.ext4"),
            base.join("templates/chrome/template.json"),
        ];
        let mut pending = Vec::new();
        for ((source, sum), dest) in self.files.iter().zip(destinations) {
            match dest.symlink_metadata() {
                Ok(_) => ensure!(
                    digest(&dest)? == *sum,
                    "refusing to replace {}; choose a clean --base-dir",
                    dest.display()
                ),
                Err(e) if e.kind() == io::ErrorKind::NotFound => pending.push((source, sum, dest)),
                Err(e) => return Err(e).with_context(|| format!("inspect {}", dest.display())),
            }
        }
        for (source, sum, dest) in pending {
            let parent = dest.parent().context("bundle destination has no parent")?;
            fs::create_dir_all(parent)?;
            let mut temp = tempfile::NamedTempFile::new_in(parent)?;
            io::copy(&mut regular_file(source)?, temp.as_file_mut())?;
            ensure!(
                digest(temp.path())? == *sum,
                "bundle file changed during installation: {}",
                source.display()
            );
            let mode = if dest.ends_with("firecracker") {
                0o755
            } else {
                0o644
            };
            temp.as_file()
                .set_permissions(fs::Permissions::from_mode(mode))?;
            temp.persist_noclobber(&dest)
                .with_context(|| format!("install {}", dest.display()))?;
        }
        Ok(())
    }
}

fn parse_sums(raw: &str) -> Result<[String; FILES.len()]> {
    let mut sums = std::array::from_fn(|_| String::new());
    for line in raw.lines() {
        let (sum, name) = line
            .split_once("  ")
            .context("invalid host bundle checksum line")?;
        let index = FILES
            .iter()
            .position(|&file| file == name)
            .with_context(|| format!("unexpected host bundle file: {name}"))?;
        ensure!(
            sum.len() == 64 && sum.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid SHA-256 for {name}"
        );
        ensure!(sums[index].is_empty(), "duplicate checksum for {name}");
        sums[index] = sum.to_ascii_lowercase();
    }
    for (name, sum) in FILES.iter().zip(&sums) {
        ensure!(!sum.is_empty(), "missing checksum for {name}");
    }
    Ok(sums)
}

fn regular_file(path: &Path) -> Result<File> {
    let meta = path
        .symlink_metadata()
        .with_context(|| format!("inspect {}", path.display()))?;
    ensure!(
        meta.is_file() && meta.len() > 0,
        "expected nonempty regular file: {}",
        path.display()
    );
    File::open(path).with_context(|| format!("open {}", path.display()))
}

fn digest(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut regular_file(path)?, &mut sha)
        .with_context(|| format!("hash {}", path.display()))?;
    Ok(format!("{:x}", sha.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(dir: &Path) {
        let checksums = FILES.map(|name| {
            let file = dir.join(name);
            fs::write(&file, name).unwrap();
            format!("{}  {name}\n", digest(&file).unwrap())
        });
        fs::write(dir.join(MANIFEST), checksums.concat()).unwrap();
    }

    #[test]
    fn rejects_bad_inputs() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        assert!(HostBundle::verify(dir.path()).is_ok());
        fs::write(dir.path().join("vmlinux"), b"corrupt").unwrap();
        assert!(HostBundle::verify(dir.path()).is_err());
        assert!(parse_sums(&format!("{}  ../vmlinux", "a".repeat(64))).is_err());
        assert!(parse_sums(&format!(
            "{}  vmlinux\n{}  vmlinux",
            "a".repeat(64),
            "a".repeat(64)
        ))
        .is_err());
        assert!(parse_sums("").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn installs_without_overwriting_existing_assets() {
        let src = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        fixture(src.path());
        let bundle = HostBundle::verify(src.path()).unwrap();
        let kernel = dest.path().join("vmlinux");
        fs::write(&kernel, b"existing").unwrap();
        assert!(bundle.install(dest.path()).is_err());
        assert!(!dest.path().join("firecracker").exists());
        fs::remove_file(&kernel).unwrap();
        bundle.install(dest.path()).unwrap();
        bundle.install(dest.path()).unwrap();
        assert_eq!(fs::read(kernel).unwrap(), b"vmlinux");
        assert!(dest.path().join("templates/chrome/template.json").is_file());
    }
}
