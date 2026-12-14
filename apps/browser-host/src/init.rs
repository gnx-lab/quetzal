use anyhow::{bail, Result};
use std::path::PathBuf;

#[cfg(target_os = "linux")]
use crate::{bundle::HostBundle, config::HostConfig, doctor};
#[cfg(target_os = "linux")]
use anyhow::Context;
#[cfg(target_os = "linux")]
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    process::Command,
};

#[cfg(target_os = "linux")]
const CHROME_BUILD_SH: &str = include_str!("../templates/chrome/build.sh");
#[cfg(target_os = "linux")]
const CHROME_TEMPLATE_JSON: &str = include_str!("../templates/chrome/template.json");
#[cfg(target_os = "linux")]
const SERVICE_API: &str = include_str!("../deploy/gnxbox-api.service");
#[cfg(target_os = "linux")]
const SERVICE_SESSION: &str = include_str!("../deploy/gnxbox@.service");

#[cfg(target_os = "linux")]
const FIRECRACKER_VERSION: &str = "v1.11.0";
#[cfg(target_os = "linux")]
const KERNEL_URL: &str =
    "https://s3.amazonaws.com/spec.ccfc.min/firecracker-ci/v1.11/x86_64/vmlinux-6.1.102";

#[allow(clippy::too_many_arguments)]
pub fn run_init(
    yes: bool,
    base_dir_override: Option<String>,
    tz_override: Option<String>,
    locale_override: Option<String>,
    allowed_clients_override: Option<String>,
    idle_freeze_override: Option<u64>,
    skip_rootfs: bool,
    bundle_dir: Option<PathBuf>,
) -> Result<()> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (
            yes,
            base_dir_override,
            tz_override,
            locale_override,
            allowed_clients_override,
            idle_freeze_override,
            skip_rootfs,
            bundle_dir,
        );
        bail!("`gnxbox init` sets up a Linux KVM host. On macOS/Windows, use `gnxbox login` and `gnxbox install-mcp`.");
    }

    #[cfg(target_os = "linux")]
    {
        if !is_root() {
            bail!("Run as root: sudo gnxbox init");
        }
        if !Path::new("/dev/kvm").exists() {
            bail!("/dev/kvm not found — enable KVM / nested virtualization on this host first.");
        }

        println!("\n🔥 Gnxbox Interactive Host Setup\n");

        let default_base =
            base_dir_override.unwrap_or_else(|| "/opt/firecracker-browser".to_string());
        let base_dir = if yes {
            default_base
        } else {
            prompt("Data directory", &default_base)?
        };

        let host_ip = detect_host_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let host_ip = if yes {
            host_ip
        } else {
            prompt("Host LAN IP (for Web UI, API & noVNC)", &host_ip)?
        };

        let lan_iface = detect_default_iface().unwrap_or_else(|| "eth0".to_string());
        let default_clients = allowed_clients_override.unwrap_or_else(|| {
            let mut list = vec![host_ip.clone()];
            if let Ok(ssh_client) = std::env::var("SSH_CLIENT") {
                if let Some(ip) = ssh_client.split_whitespace().next() {
                    if !ip.is_empty() && !list.contains(&ip.to_string()) {
                        list.push(ip.to_string());
                    }
                }
            }
            list.join(",")
        });
        let allowed_clients = if yes {
            default_clients
        } else {
            prompt(
                "Allowed client IPs/CIDRs for :18085 & CDP (comma-separated)",
                &default_clients,
            )?
        };

        let default_idle = idle_freeze_override.unwrap_or(15).to_string();
        let idle_freeze: u64 = if yes {
            default_idle.parse().unwrap_or(15)
        } else {
            prompt(
                "Auto-idle freeze timeout in minutes (0 = off)",
                &default_idle,
            )?
            .parse()
            .unwrap_or(15)
        };

        if let Some(dir) = bundle_dir {
            if std::env::consts::ARCH != "x86_64" {
                bail!("the offline Chrome host bundle requires Linux x86_64");
            }
            let missing: Vec<_> = doctor::HOST_TOOLS
                .into_iter()
                .chain(["systemctl"])
                .filter(|tool| !doctor::has_bin(tool))
                .collect();
            if !missing.is_empty() {
                bail!(
                    "offline host prerequisites missing: {}; install them from local OS media",
                    missing.join(", ")
                );
            }
            println!(
                "\n==> Verifying and installing local host bundle at {}",
                dir.display()
            );
            HostBundle::verify(&dir)?.install(Path::new(&base_dir))?;
        } else {
            // 1. Ensure minimal host packages (Debian/Ubuntu/Proxmox)
            println!(
                "\n==> 1/5 Checking host prerequisites (nftables, iproute2, e2fsprogs, curl)..."
            );
            ensure_host_packages()?;

            // 2. Ensure Firecracker binary + vmlinux kernel
            fs::create_dir_all(&base_dir)?;
            println!("==> 2/5 Ensuring Firecracker {FIRECRACKER_VERSION} and Linux 6.1 kernel...");
            ensure_firecracker_assets(Path::new(&base_dir))?;

            // 3. Build Chrome rootfs template if missing
            let tmpl_img = Path::new(&base_dir).join("templates/chrome/rootfs.ext4");
            let legacy_img = Path::new(&base_dir).join("base-rootfs.ext4");
            if !skip_rootfs && !tmpl_img.exists() && !legacy_img.exists() {
                let do_build = if yes {
                    true
                } else {
                    prompt_yes_no(
                        "Build default Ubuntu 24.04 + Chrome + uBO Lite template now (~3-5 min)?",
                        true,
                    )?
                };
                if do_build {
                    let tz = tz_override.unwrap_or_else(detect_timezone);
                    let locale = locale_override.unwrap_or_else(|| "en_US.UTF-8".to_string());
                    let tz = if yes {
                        tz
                    } else {
                        prompt("Guest Chrome timezone", &tz)?
                    };
                    let locale = if yes {
                        locale
                    } else {
                        prompt("Guest Chrome locale", &locale)?
                    };
                    println!("==> 3/5 Building default 'chrome' Firecracker template...");
                    build_embedded_chrome_template(Path::new(&base_dir), &tz, &locale)?;
                } else {
                    println!("==> 3/5 Skipped Chrome rootfs build.");
                }
            } else {
                println!("==> 3/5 Skipped Chrome template build.");
            }
        }

        // 4. Write /etc/gnxbox.env + systemd units
        println!("==> 4/5 Writing /etc/gnxbox.env and systemd units...");
        let env_path = Path::new("/etc/gnxbox.env");
        let token = match read_existing_token(env_path) {
            Some(token) => token,
            None => generate_hex_token()?,
        };
        let env_body = format!(
            "GNXBOX_DIR={base_dir}\n\
             GNXBOX_HOST_LAN_IP={host_ip}\n\
             GNXBOX_LAN_CIDR=192.168.0.0/16\n\
             GNXBOX_PROXY_HOST_IP={host_ip}\n\
             GNXBOX_ALLOWED_CLIENT_IPS={allowed_clients}\n\
             GNXBOX_LAN_IF={lan_iface}\n\
             GNXBOX_BUILTIN_PROXY=true\n\
             GNXBOX_API_PORT=18085\n\
             GNXBOX_IDLE_FREEZE_MIN={idle_freeze}\n\
             GNXBOX_API_TOKEN={token}\n"
        );
        fs::write(env_path, env_body)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(env_path, fs::Permissions::from_mode(0o600))?;
        }

        fs::write("/etc/systemd/system/gnxbox-api.service", SERVICE_API)?;
        fs::write("/etc/systemd/system/gnxbox@.service", SERVICE_SESSION)?;
        let status = Command::new("systemctl").arg("daemon-reload").status()?;
        if !status.success() {
            bail!("systemctl daemon-reload failed: {status}");
        }
        let status = Command::new("systemctl")
            .args(["enable", "--now", "gnxbox-api.service"])
            .status()?;
        if !status.success() {
            bail!("could not start gnxbox-api.service: {status}");
        }

        // 5. Preflight doctor
        println!("==> 5/5 Running gnxbox doctor:\n");
        let mut cfg = HostConfig::from_env();
        cfg.base_dir = base_dir.into();
        let report = doctor::run_doctor(&cfg);
        for c in &report.checks {
            let mark = if c.ok {
                "OK  "
            } else if c.required {
                "FAIL"
            } else {
                "WARN"
            };
            println!("  [{mark}] {:24} {}", c.name, c.detail);
        }

        if !report.ok {
            bail!("required host checks failed; review the results above");
        }
        println!("\n✅ Gnxbox is ready!");
        println!("  Web UI:     http://{host_ip}:18085/");
        println!("  Token file: /etc/gnxbox.env (GNXBOX_API_TOKEN)");
        println!("\nConnect your laptop / coding agent in 2 commands:");
        println!("  gnxbox login --url http://{host_ip}:18085 --token <GNXBOX_API_TOKEN>");
        println!("  gnxbox install-mcp antigravity --auto-route   # or: claude-code | cursor | codex | opencode");
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn prompt(label: &str, default: &str) -> Result<String> {
    print!("  {label} [{default}]: ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let trimmed = line.trim();
    if trimmed.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

#[cfg(target_os = "linux")]
fn prompt_yes_no(label: &str, default_yes: bool) -> Result<bool> {
    let hint = if default_yes { "Y/n" } else { "y/N" };
    print!("  {label} [{hint}]: ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let t = line.trim().to_ascii_lowercase();
    if t.is_empty() {
        Ok(default_yes)
    } else {
        Ok(matches!(t.as_str(), "y" | "yes"))
    }
}

#[cfg(target_os = "linux")]
fn detect_host_ip() -> Option<String> {
    let out = Command::new("hostname").arg("-I").output().ok()?;
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(|s| s.to_string())
}

#[cfg(target_os = "linux")]
fn detect_default_iface() -> Option<String> {
    let out = Command::new("ip")
        .args(["route", "show", "default"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .windows(2)
        .find(|w| w[0] == "dev")
        .map(|w| w[1].to_string())
}

#[cfg(target_os = "linux")]
fn detect_timezone() -> String {
    fs::read_to_string("/etc/timezone")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UTC".to_string())
}

#[cfg(target_os = "linux")]
fn read_existing_token(env_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(env_path).ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("GNXBOX_API_TOKEN=") {
            let tok = rest.trim().trim_matches('"').trim_matches('\'');
            if !tok.is_empty() {
                return Some(tok.to_string());
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn generate_hex_token() -> Result<String> {
    if let Ok(out) = Command::new("openssl")
        .args(["rand", "-hex", "24"])
        .output()
    {
        if out.status.success() {
            let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !t.is_empty() {
                return Ok(t);
            }
        }
    }
    let mut bytes = [0; 24];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(target_os = "linux")]
fn ensure_host_packages() -> Result<()> {
    let required = ["nft", "ip", "debugfs", "curl", "tar"];
    let missing = required.iter().any(|bin| {
        Command::new("which")
            .arg(bin)
            .output()
            .map(|o| !o.status.success())
            .unwrap_or(true)
    });
    if !missing {
        return Ok(());
    }
    if Command::new("which")
        .arg("apt-get")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        let st = Command::new("apt-get").args(["update", "-qq"]).status()?;
        if !st.success() {
            bail!("apt-get update failed");
        }
        let st = Command::new("apt-get")
            .env("DEBIAN_FRONTEND", "noninteractive")
            .args([
                "install",
                "-y",
                "-qq",
                "nftables",
                "iproute2",
                "e2fsprogs",
                "curl",
                "ca-certificates",
                "openssl",
            ])
            .status()?;
        if !st.success() {
            bail!("apt-get install prerequisites failed");
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn ensure_firecracker_assets(base_dir: &Path) -> Result<()> {
    let fc_bin = base_dir.join("firecracker");
    if !fc_bin.exists() {
        let url = format!(
            "https://github.com/firecracker-microvm/firecracker/releases/download/{FIRECRACKER_VERSION}/firecracker-{FIRECRACKER_VERSION}-x86_64.tgz"
        );
        let tmp = base_dir.join(".fc-download");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp)?;
        let tgz = tmp.join("fc.tgz");
        let st = Command::new("curl")
            .args(["-fsSL", &url, "-o", &tgz.to_string_lossy()])
            .status()
            .context("download firecracker")?;
        if !st.success() {
            bail!("failed to download Firecracker from {url}");
        }
        let st = Command::new("tar")
            .args(["-xzf", &tgz.to_string_lossy(), "-C", &tmp.to_string_lossy()])
            .status()?;
        if !st.success() {
            bail!("failed to extract Firecracker archive");
        }
        let extracted = tmp.join(format!(
            "release-{FIRECRACKER_VERSION}-x86_64/firecracker-{FIRECRACKER_VERSION}-x86_64"
        ));
        fs::copy(&extracted, &fc_bin)
            .with_context(|| format!("copy {} to {}", extracted.display(), fc_bin.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&fc_bin, fs::Permissions::from_mode(0o755))?;
        }
        let _ = fs::remove_dir_all(&tmp);
    }

    let kernel = base_dir.join("vmlinux");
    if !kernel.exists() {
        let st = Command::new("curl")
            .args(["-fsSL", KERNEL_URL, "-o", &kernel.to_string_lossy()])
            .status()
            .context("download vmlinux kernel")?;
        if !st.success() {
            bail!("failed to download vmlinux from {KERNEL_URL}");
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn build_embedded_chrome_template(base_dir: &Path, tz: &str, locale: &str) -> Result<()> {
    let tmp = base_dir.join(".template-build");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp)?;
    let script = tmp.join("build.sh");
    fs::write(&script, CHROME_BUILD_SH)?;
    fs::write(tmp.join("template.json"), CHROME_TEMPLATE_JSON)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
    }
    let st = Command::new("bash")
        .arg(&script)
        .env("GNXBOX_DIR", base_dir)
        .env("GNXBOX_GUEST_TZ", tz)
        .env("GNXBOX_GUEST_LOCALE", locale)
        .status()
        .context("run embedded templates/chrome/build.sh")?;
    let _ = fs::remove_dir_all(&tmp);
    if !st.success() {
        bail!("Chrome template build failed (exit {st})");
    }
    Ok(())
}
