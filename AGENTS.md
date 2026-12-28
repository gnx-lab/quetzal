# Quetzal · GNX Lab fork

Quetzal ships the `gnxbox` Runtime, Access client, and SDK. Keep fork work in `gnx-lab/quetzal`. GNX Hybrid owns the `fungi` source and releases; Quetzalcóatl owns Setup, WSL/OCI/LXC deployment, and the installed B3 acceptance record. Do not use `gnx-node` or upstream repositories as destinations for this work.

## Working agreements

- This fork targets Linux x86-64, Linux ARM64 and Windows x86-64. macOS is out of scope until explicitly reopened; do not add macOS jobs, packages, or release gates. Historical evidence from upstream is not a current support commitment.
- Bundle the published GNX Hybrid executable pinned by release and SHA-256. Resolve the Rust client dependencies from the same GNX Hybrid revision. Do not patch or rebuild upstream Fungi as a fallback.
- In B3, the invitation is scoped to one viewer without `device trust`. Fungi transports the viewer; Caddy is the administration gateway. Keep the two paths separate, and do not claim installed B3 from a transport or package test.
- Keep the current contract and observed evidence in `docs/local/architecture.html`; Markdown links to the contract or gives commands. Do not treat GitHub Actions artifacts as published releases.

- Keep host-specific IPs, LAN CIDRs, and API tokens out of source and Git; load them from `/etc/fc-browser.env` via `HostConfig::from_env()`.
- Preserve strict default-`DROP` `nftables` egress isolation on `fc-br*` (`table inet fc_browser`) and never touch Proxmox `pve-firewall` tables.
- Keep `SessionMeta` JSON compatible with `/opt/firecracker-browser/sessions/*/meta.json` and the `fc-browser` HTTP API contract consumed by `nono-agent`.
- Run `cargo test` and `cargo clippy --all-targets` before committing.
