#[cfg(any(target_os = "linux", test))]
use std::fs;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::process::Command;

use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};

const FILES: [&str; 4] = ["firecracker", "vmlinux", "rootfs.ext4", "template.json"];
const MANIFEST: &str = "SHA256SUMS.txt";
#[cfg(windows)]
const HELPERS: [&str; 2] = ["quetzal-access.exe", "fungi.exe"];
#[cfg(not(windows))]
const HELPERS: [&str; 2] = ["quetzal-access", "fungi"];

#[derive(Clone, Copy)]
pub(crate) enum Helper {
    Access,
    Fungi,
}

impl Helper {
    pub(crate) fn command(self) -> Result<Command> {
        let exe = std::env::current_exe()?;
        let dir = exe
            .parent()
            .context("missing executable directory")?
            .join("libexec");
        let index = self as usize;
        let sums = read_manifest(&dir, &HELPERS, option_env!("GNXBOX_HELPERS_SHA256"))?;
        let path = dir.join(HELPERS[index]);
        verify_file(&path, &sums[index])?;
        let mut command = Command::new(path);
        command
            .env_remove("GNXBOX_API_TOKEN")
            .env_remove("FC_BROWSER_API_TOKEN");
        Ok(command)
    }

    pub(crate) fn run(self, args: Vec<std::ffi::OsString>) -> Result<()> {
        let mut command = self.command()?;
        command.args(args);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            Err(command.exec().into())
        }
        #[cfg(not(unix))]
        std::process::exit(command.status()?.code().unwrap_or(1))
    }
}

fn verify_file(path: &Path, sum: &str) -> Result<()> {
    ensure!(digest(path)? == sum, "SHA-256 mismatch: {}", path.display());
    Ok(())
}

fn read_manifest<const N: usize>(
    dir: &Path,
    files: &[&str; N],
    expected: Option<&str>,
) -> Result<[String; N]> {
    let mut raw = String::new();
    regular_file(&dir.join(MANIFEST))?
        .take(4097)
        .read_to_string(&mut raw)?;
    ensure!(raw.len() <= 4096, "bundle checksum list is too large");
    if let Some(expected) = expected {
        ensure!(
            format!("{:x}", Sha256::digest(raw.as_bytes())) == expected,
            "SHA-256 mismatch: {MANIFEST}"
        );
    }
    parse_sums(&raw, files)
}

pub struct HostBundle {
    #[cfg(target_os = "linux")]
    template: &'static str,
    #[cfg(target_os = "linux")]
    files: Vec<(PathBuf, String)>,
}

impl HostBundle {
    pub fn verify(dir: &Path) -> Result<Self> {
        let sums = read_manifest(dir, &FILES, option_env!("GNXBOX_HOST_SHA256"))?;
        let [firecracker, kernel, rootfs, template_json] = FILES;
        let [firecracker_sum, kernel_sum, rootfs_sum, template_sum] = &sums;
        let mut spec = Vec::new();
        regular_file(&dir.join(template_json))?
            .take(65537)
            .read_to_end(&mut spec)?;
        ensure!(spec.len() <= 65536, "host template.json is too large");
        ensure!(
            format!("{:x}", Sha256::digest(&spec)) == *template_sum,
            "SHA-256 mismatch: {template_json}"
        );
        let spec: serde_json::Value =
            serde_json::from_slice(&spec).context("invalid host template.json")?;
        let _template = match spec.get("name").and_then(serde_json::Value::as_str) {
            Some("chrome") => "chrome",
            Some("chromium") => "chromium",
            _ => anyhow::bail!("unsupported host template; expected chrome or chromium"),
        };
        for (name, sum) in [
            (firecracker, firecracker_sum),
            (kernel, kernel_sum),
            (rootfs, rootfs_sum),
        ] {
            verify_file(&dir.join(name), sum)?;
        }
        Ok(Self {
            #[cfg(target_os = "linux")]
            template: _template,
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

        let template_dir = base.join("templates").join(self.template);
        let destinations = [
            base.join("firecracker"),
            base.join("vmlinux"),
            template_dir.join("rootfs.ext4"),
            template_dir.join("template.json"),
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

fn parse_sums<const N: usize>(raw: &str, files: &[&str; N]) -> Result<[String; N]> {
    let mut sums = std::array::from_fn(|_| String::new());
    for line in raw.lines() {
        let (sum, name) = line
            .split_once("  ")
            .context("invalid bundle checksum line")?;
        let index = files
            .iter()
            .position(|&file| file == name)
            .with_context(|| format!("unexpected bundle file: {name}"))?;
        ensure!(
            sum.len() == 64 && sum.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid SHA-256 for {name}"
        );
        ensure!(sums[index].is_empty(), "duplicate checksum for {name}");
        sums[index] = sum.to_ascii_lowercase();
    }
    for (name, sum) in files.iter().zip(&sums) {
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

    fn fixture(dir: &Path, template: &str) {
        let checksums = FILES.map(|name| {
            let file = dir.join(name);
            if name == "template.json" {
                fs::write(&file, serde_json::json!({ "name": template }).to_string()).unwrap();
            } else {
                fs::write(&file, name).unwrap();
            }
            format!("{}  {name}\n", digest(&file).unwrap())
        });
        fs::write(dir.join(MANIFEST), checksums.concat()).unwrap();
    }

    #[test]
    fn rejects_bad_inputs() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path(), "../wrong");
        assert!(HostBundle::verify(dir.path()).is_err());
        fixture(dir.path(), "chrome");
        assert!(HostBundle::verify(dir.path()).is_ok());
        fs::write(dir.path().join("vmlinux"), b"corrupt").unwrap();
        assert!(HostBundle::verify(dir.path()).is_err());
        assert!(parse_sums(&format!("{}  ../vmlinux", "a".repeat(64)), &FILES).is_err());
        assert!(parse_sums(
            &format!("{}  vmlinux\n{}  vmlinux", "a".repeat(64), "a".repeat(64)),
            &FILES
        )
        .is_err());
        assert!(parse_sums("", &FILES).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn installs_without_overwriting_existing_assets() {
        let src = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        fixture(src.path(), "chromium");
        let bundle = HostBundle::verify(src.path()).unwrap();
        let kernel = dest.path().join("vmlinux");
        fs::write(&kernel, b"existing").unwrap();
        assert!(bundle.install(dest.path()).is_err());
        assert!(!dest.path().join("firecracker").exists());
        fs::remove_file(&kernel).unwrap();
        bundle.install(dest.path()).unwrap();
        bundle.install(dest.path()).unwrap();
        assert_eq!(fs::read(kernel).unwrap(), b"vmlinux");
        assert!(dest.path().join("templates/chromium/template.json").is_file());
        fixture(src.path(), "chrome");
        HostBundle::verify(src.path())
            .unwrap()
            .install(dest.path())
            .unwrap();
        assert!(dest.path().join("templates/chrome/template.json").is_file());
        assert!(dest.path().join("templates/chromium/template.json").is_file());
    }
}
