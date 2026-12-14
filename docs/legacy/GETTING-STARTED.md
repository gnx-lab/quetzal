# Gnxbox

[![CI](https://github.com/mayas-alas/quetzal/actions/workflows/ci.yml/badge.svg)](https://github.com/mayas-alas/quetzal/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/mayas-alas/quetzal?color=orange)](https://github.com/mayas-alas/quetzal/releases/latest)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](../../LICENSE-MIT)
[![Binary](https://img.shields.io/badge/binary-6.9%20MiB%20Rust-f97316)](https://github.com/mayas-alas/quetzal/releases/latest)


> **Hardware-isolated Chrome microVMs for AI agents — with 5 ms frozen snapshots, live noVNC co-piloting, and Freeze-on-Ask domain approvals.**

Single **`5 MiB` Rust binary**. Zero Docker. Zero Kubernetes. Zero Postgres. Runs on any Linux `x86_64` host with `/dev/kvm` (bare metal, Proxmox, or nested-virt cloud VM).

![Gnxbox Demo: 5.1 ms warm restore, Freeze-on-Ask blocking exfiltration, out-of-band debugfs audit, and 0 MiB auto-idle freeze](demo.gif)

---

## Why Gnxbox?

AI browser agents usually force an ugly choice: run Chrome on your own desktop (one prompt injection away from stealing every cookie you own), or spin up heavy Docker/cloud stacks that share a kernel and lose your logged-in state on every restart.

**Gnxbox** gives every agent session its own **Firecracker microVM** running **real Google Chrome**:

- **5.1 ms freeze & rollback:** Log into LinkedIn, GitHub, or an internal portal once via `noVNC`, take a snapshot, and restore that exact RAM + disk state in **~5 ms** — or auto-freeze idle sessions to `0%` CPU / `0` RAM.
- **Watch & co-pilot live:** Every session streams over `noVNC` so you can watch the agent click in real time and take over the mouse/keyboard for 2FA, logins, or CAPTCHAs.
- **Zero-trust egress + Freeze-on-Ask:** Each microVM sits on an isolated point-to-point `/30` TAP (`fc-brN`, off your LAN broadcast domain). Host `nftables` drops **all** WAN, LAN, DNS, and host traffic except the session's built-in domain-allowlist proxy (`anti-SSRF` blocks all private/RFC1918/CGNAT IPs). Turn on **Freeze-on-Ask** to pause unknown domains and let a **human or a separate AI triage agent** approve/deny live over REST, SSE, or MCP.
- **Native MCP + Automatic Domain Routing:** Plug a single `chrome_devtools` MCP (`gnxbox cdp-mcp --auto-route`) into Antigravity, Claude Code, Cursor, Codex, or OpenCode. Matching domains automatically thaw and route into their dedicated Firecracker microVM (like Firefox Multi-Account Containers, with hardware isolation), with a live **MCP & CDP Action Audit Trail** and built-in **Dark/Light Web UI** (`http://<host>:18085/`).

---

## Built-in Web UI & Multi-Account Containers

![Gnxbox Web UI: Multi-Account Firecracker Containers, Freeze-on-Ask, and Live MCP/CDP Audit Trail](webui.png)

---

## Architecture

![Gnxbox Architecture](architecture.drawio.png)

---

## Measured Benchmarks *(Proxmox KVM host, `2 vCPU`, `2.5 GiB` RAM)*

| Operation | Measured |
| --- | --- |
| **Snapshot restore** (full `2.5 GiB` Chrome RAM + disk) | **`5.1 ms`** *(demand-paged)* |
| **Cold boot** (Linux `6.1` + Chrome + noVNC + Playwright MCP) | **`~3.5 s`** |
| **Playwright MCP navigate + a11y snapshot** (`example.gnx` / Wikipedia 1,529 links) | **`74 ms`** / **`803 ms`** |
| **Single Rust binary size** (`gnxbox` CLI + API + proxy + bridge + MCP) | **`5.1 MiB`** |

---

## How It Compares

| Feature | **Gnxbox** | Docker + Playwright | Managed Cloud (E2B / Browserbase) |
| --- | --- | --- | --- |
| **Kernel isolation** | Hardware KVM (Firecracker) | Shared host kernel | Varies / remote cloud |
| **5 ms RAM+disk rollback** | Yes | No (cold restart) | Limited / paid |
| **Residential home IP** | Yes (self-hosted) | Yes | Datacenter IP (bot flags) |
| **Kernel-enforced per-session allowlist + Freeze-on-Ask** | Built-in (`nftables` + Rust proxy) | DIY | DIY |
| **Host footprint** | 1 Rust binary (`5 MiB`) | Docker daemon + compose | External SaaS |

---

## 60-Second Quickstart

**Prerequisites:**
- **Host:** Any Linux `x86_64` box with `/dev/kvm` (bare metal, Proxmox, or nested-virt cloud VM).
- **Laptop / Client:** Linux, macOS, or Windows (no `/dev/kvm`, no Docker, no Python needed).

```bash
# 1. On your Linux KVM host (downloads single binary + runs interactive wizard):
curl -fsSL https://raw.githubusercontent.com/mayas-alas/quetzal/main/scripts/install.sh | sudo bash
sudo gnxbox init
# -> Fetches Firecracker + Linux 6.1 kernel, builds the Chrome + uBO Lite template,
#    writes /etc/gnxbox.env, starts gnxbox-api.service, and prints your Web UI URL!

# 2. On your laptop / coding-agent machine (macOS / Linux / Windows):
curl -fsSL https://raw.githubusercontent.com/mayas-alas/quetzal/main/scripts/install.sh | bash
gnxbox login --url http://<host>:18085 --token "$GNXBOX_API_TOKEN"
gnxbox install-mcp antigravity --auto-route   # or: claude-code | cursor | codex | opencode
```

Open **`http://<host>:18085/`** to manage microVMs, configure **Domain Auto-Routing** (`*.github.com → github-work`), approve **Freeze-on-Ask** requests, and watch the **Live MCP & CDP Action Audit Trail**.

*(Prefer building from source? `git clone https://github.com/mayas-alas/quetzal && cd quetzal && cargo build --release --locked && sudo ./scripts/setup.sh`.)*

---

## Plug Into Antigravity / Claude Code / Cursor / Codex / OpenCode (MCP)

### 1. Remote Chrome DevTools MCP (`chrome_devtools` — 2 commands)

Install the single `gnxbox` binary on your laptop (no `/dev/kvm`, no Python, no Docker required on the client):

```bash
# Direct (LAN / Tailscale — add your PC IP to GNXBOX_ALLOWED_CLIENT_IPS on the host):
gnxbox login --url http://<host>:18085 --token "$GNXBOX_API_TOKEN" --session antigravity

# Or via an allowed SSH jump host (zero secrets stored on laptop):
gnxbox login --url http://<host>:18085 --ssh-jump user@jump-host --session antigravity

# Auto-wire your coding agent of choice:
gnxbox install-mcp antigravity   # writes ~/.gemini/config/mcp_config.json (works with /browser!)
gnxbox install-mcp claude-code   # writes ~/.claude.json
gnxbox install-mcp cursor        # writes ~/.cursor/mcp.json
gnxbox install-mcp codex         # updates ~/.codex/config.toml
gnxbox install-mcp opencode      # updates ~/.config/opencode/opencode.json
```

`gnxbox cdp-mcp <session>` connects `chrome-devtools-mcp` directly to Gnxbox's Bearer-authenticated, auto-thawing **`/sessions/{name}/cdp`** WebSocket endpoint (`~5 ms` thaw from `auto-idle`/`clean` snapshot, `0 MiB` RAM when idle). Need a plain `http://127.0.0.1:9222` endpoint for Playwright/Puppeteer/DevTools? Run `gnxbox cdp-tunnel <session> --port 9222`.

### 2. Control-Plane MCP (sessions, snapshots, allowlists, Freeze-on-Ask approvals)

Add Gnxbox's Control-Plane MCP (keep it separate from untrusted browsing sessions, or gate approvals with a human/triage skill):

```json
{
  "mcpServers": {
    "gnxbox": {
      "command": "gnxbox",
      "args": ["mcp"]
    }
  }
}
```

Or connect remotely via Streamable HTTP (`POST http://<host>:18085/mcp` with `Authorization: Bearer <token>`).

---

## Zero-Dependency Python SDK (Human or AI Triage)

```bash
pip install -e ./python
```

```python
from gnxbox import GnxboxClient

client = GnxboxClient("http://127.0.0.1:18085", token="...")

with client.session("linkedin", allow=["*.linkedin.com", "*.licdn.com"], ask_mode=True) as box:
    # Plug in a policy function or an LLM security-triage agent!
    box.on_domain_request(lambda req: "allow_once" if req.host.endswith(".licdn.com") else "deny")

    print("Watch / log in:", box.vnc_url)
    print("Playwright MCP:", box.mcp_url)
    box.snapshot("logged-in")  # ~5 ms restore next run
```

See [sdk/python/examples/triage_agent.py](../../sdk/python/examples/triage_agent.py) for a complete runnable example.

---

## Zero-Dependency Go SDK

```go
import "github.com/mayas-alas/quetzal/sdk/go"

client := gnxbox.New("http://127.0.0.1:18085", token)
sess, _ := client.CreateSession(ctx, gnxbox.CreateOptions{
    Name:      "linkedin",
    Template:  "chrome",
    Allowlist: "*.linkedin.com\n*.licdn.com\n",
})
_, _ = client.Snapshot(ctx, sess.Name, "logged-in", false)
```

---

## Pluggable VM Templates

Templates live in `<GNXBOX_DIR>/templates/<name>/` (`rootfs.ext4` + `template.json`):

```bash
gnxbox templates                                    # list installed templates
gnxbox create work --template chrome --url https://github.com
gnxbox diff work clean --path /home/browser/Downloads  # out-of-band download audit
gnxbox doctor                                       # 1-second host preflight check
```

To create a custom template (e.g., `firefox`, `ubuntu-dev`, or a stripped headless image), copy [templates/chrome/](../../apps/browser-host/templates/chrome/) and adjust `template.json` + `build.sh`.

---

## Built-in Web UI & HTTP / SSE / MCP API (`gnxbox serve`)

Open **`http://<host>:18085/`** for the self-contained single-file dashboard (active & frozen microVMs, 1-click ~5 ms thaw/snapshot/restore, `noVNC` + VNC password copy, `enforce`/`ask`/`audit` proxy switcher, inline allowlist editor, live Freeze-on-Ask approvals, and out-of-band Downloads diff).

All API routes require `Authorization: Bearer $GNXBOX_API_TOKEN`:

- `GET /` · `GET /ui` *(embedded Web UI with Dark/Light mode, Domain Auto-Routing & Live Action Audit Trail)*
- `GET /health` · `GET /templates` · `GET/PUT /routes` · `POST /mcp` *(11 Control-Plane MCP tools)*
- `GET/WS /sessions/{name}/cdp` *(authenticated auto-thaw CDP proxy with server-side action auditing)*
- `GET/POST/DELETE /sessions/{name}/audit` *(per-session MCP + CDP + control-plane audit trail)*
- `GET /sessions` · `POST /sessions` · `GET /sessions/{name}/inspect` · `GET /sessions/{name}/diff?snap=<snap>`
- `POST /sessions/{name}/start` · `stop` · `thaw` · `snapshot` · `restore`
- `GET/POST /sessions/{name}/vnc-password`
- `GET/PUT /sessions/{name}/allowlist` · `PUT /sessions/{name}/ask-mode`
- `GET /sessions/{name}/requests` · `POST /sessions/{name}/requests/{id}` · `GET /sessions/{name}/events` *(SSE)*
- Auto-idle freeze: `gnxbox serve --idle-freeze-min 15` snapshots (`auto-idle`) and stops idle microVMs automatically (`0%` CPU / `0` RAM), ready to `thaw` in ~5 ms.

---

## Related Projects

- Need **rootless Linux 7.x sandboxes on macOS, Windows, or Linux without `/dev/kvm`** (for CLI tools, Copy-on-Write `:cow` code workspaces, or wrapping untrusted `npx`/`uvx` MCP servers)? Check out **[`unkernel-rs`](https://github.com/NJannasch/unkernel-rs)** (`pip install unkernel-rs` / `cargo install unkernel-rs`).
- Engineering deep-dive & benchmarks: **[5 ms Chrome MicroVMs for AI Agents on `njannasch.dev`](https://njannasch.dev/blog/gnxbox-5ms-firecracker-chrome-microvms/)**.
- Fungi ecosystem **[fungi web](https://github.com/enbop/fungi)**.
---

## License

Dual-licensed under either of:

- [MIT License](../../LICENSE-MIT)
- [Apache License, Version 2.0](../../LICENSE-APACHE)

at your option.
