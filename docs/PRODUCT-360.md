# Quetzal / Project 360°

**Governed Edge Infrastructure — Own the execution.**

Give AI and human operators a place to work, a network they can govern and a state they can keep. On infrastructure you operate.

The execution environment is the product. The browser is the first workload.

Current release: [0.1.0-beta.7](https://github.com/mayas-alas/quetzal/releases/tag/v0.1.0-beta.7). Historical review: 2026-12-16 · [a647fb5](https://github.com/mayas-alas/quetzal/tree/a647fb58a8fd44091eef5c15c577952e28f2d6c8) · reference release `0.1.0-beta.6`. Not a production certification.

## 01 · Commercial highlights

### 01 / Control the environment
Separate task, account and project state in dedicated sessions.

### 02 / Govern the connection
Put outbound policy at the host boundary, not only in the automation logic.

### 03 / Keep a human in reach
Intervene in the same desktop when the workflow needs a decision.

### 04 / Connect only what matters
Publish a specific service through a VPN-style connection with device trust.

### 05 / Preserve the work
Keep disks, capture checkpoints and manage idle execution.

### 06 / Choose the edge
Run on a prepared self-hosted system; operate from supported clients.

## 02 · Feature portfolio

| Capability | Benefit | Scope / evidence |
|---|---|---|
| **Dedicated execution** · Execution | Reduce shared execution state. | A separate microVM, disk and network for each session. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md) |
| **Browser workspace** · Execution | Start with a practical workload, not an empty VM. | A packaged graphical browser workload, ready for web tasks. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/templates/chromium/template.json) |
| **Persistent sessions** · Execution | Keep task context between runs. | Stop and restart a session with its existing disk. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs) |
| **Checkpoints & recovery** · Execution | Recover a known state rather than rebuild it. | Capture memory and disk; restore replaces the current disk. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md) |
| **Idle resource control** · Execution | Release compute when the workflow is quiet. | Configured network-idle freeze and subsequent thaw. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md) |
| **Per-session egress** · Governance | Define where each session can connect. | Host firewall and proxy enforce configured outbound policy. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/net.rs) |
| **Time-bound approvals** · Governance | Handle a dependency without adding a permanent allow rule. | Exact-host exception for 300 seconds, not one connection. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/proxy.rs#L207-L259) |
| **Activity inspection** · Governance | Make investigation and troubleshooting more practical. | Session activity history, diagnostics and selected event records. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/audit.rs) |
| **Service-scoped VPN** · Connectivity | Reach a selected service without publishing the whole host. | Authorized devices open published services through local endpoints. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/access/README.md) |
| **Revocable desktop sharing** · Connectivity | Collaborate without including administrative interfaces in the share. | Temporarily publish the active session desktop; withdraw the publication. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/share.rs) |
| **Direct transport** · Connectivity | Demonstrate a viable transport path; physical networks still need testing. | A direct QUIC round trip is documented on Windows–WSL. [Reported proof](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md) |
| **Live human intervention** · Interaction | Work on the same active desktop when automation needs help. | Authorized same-origin viewer; separate desktop password. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/viewer.rs) |
| **Automation interfaces** · Integration | Connect existing tools instead of replacing your stack. | Authenticated HTTP control, MCP, browser control and Go/Python SDKs. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md) |
| **Domain-to-session routing** · Integration | Organize tasks by account or destination. | Select a session by domain without granting egress permission. [Implemented](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/mux.rs) |
| **Offline-ready packages** · Delivery | Choose where the workload runs and prepare delivery in advance. | Four published platform packages; only Linux x86_64 is a host. [Published](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/README.md) |

## 03 · Architecture

Interaction → Control → Execution → Network policy. Connectivity is an independent service path, not a replacement for egress policy.

### 01 / Interaction
Agents use the authenticated control interface; operators use a browser-based remote desktop. SDKs support integration with existing software.

**Boundary:** An administrative credential is not a per-user role. Viewer authorization and desktop authentication are separate. [Source](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md)

### 02 / Control
The control layer provisions, starts, stops, inspects and restores sessions, and assigns outbound policy. Domain routing selects the execution context.

**Boundary:** Routing is not permission. Privileged host operations and identity scopes require additional hardening for multi-tenant use. [Source](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/server.rs)

### 03 / Execution
Each session runs a microVM with its own disk and virtual network. A packaged graphical browser is the initial workload. Snapshots and idle controls manage its state.

**Boundary:** Host requires Linux x86_64 with KVM. Isolation and recovery require live acceptance on the intended host. [Source](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs)

### 04 / Network policy
Host firewall rules and a proxy constrain session egress. An exact-host approval lasts five minutes and adds no persistent permission when used in temporary mode.

**Boundary:** Policy depends on host configuration and mode. Existing streams and expiry must be tested separately. [Source](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/proxy.rs#L207-L259)

### 05 / Connectivity
A trusted peer opens a local endpoint for a published service. The connectivity layer can operate independently of the execution layer.

**Boundary:** Service-scoped VPN is a commercial descriptor, not a full-device VPN or a subnet-routing claim. [Source](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/access/README.md)

## 04 · VPN and edge

Service-scoped VPN is proposed commercial terminology for trusted peer-to-service connectivity, not a claim of full-device VPN or subnet routing.

### Remote desktop
Local endpoint → trusted connection → desktop

Share the running desktop without including the administrative API or automation interfaces in the publication. Withdraw the share without stopping the task.

**Limit:** Separate desktop password required. Live remote acceptance remains pending.

### Edge service
Local endpoint → trusted connection → published service

Expose a selected internal web service through an authorized local endpoint. This can operate without the execution runtime.

**Limit:** A reachable peer path or configured relay is needed; cross-network validation remains pending.

### Session egress
Session network → host policy → approved destination

The workload uses its own outbound policy; a new destination can trigger an approval decision in Ask mode.

**Limit:** Egress is separate from the service access path. This is a policy illustration, not live telemetry.

## 05 · Market applications

### AI infrastructure — Platform engineering / agent builders
Problem: Browser agents share environments or lose task context when an exception occurs.

Approach: Run a web task in its own session; constrain egress; intervene in the same desktop.

Pilot measurement: Task completion, recovery time, policy outcomes. (Current browser workload).

### Security engineering — Security architects / automation owners
Problem: Automation can reach destinations outside the intended workflow.

Approach: Define egress, demonstrate a denial and a time-bound approval, inspect session events.

Pilot measurement: Unauthorized destination test results, approval expiry, evidence quality. (Controlled pilot).

### Digital operations — Operations / workflow integrators
Problem: Interactive exceptions interrupt a task and force operators to recreate context.

Approach: Use a dedicated workspace with authorized human intervention and checkpoint recovery.

Pilot measurement: Exception handling time, task success, operator effort. (Current browser workload).

### Edge & self-hosting — Infrastructure teams / managed service providers
Problem: Teams want selected services and execution environments on infrastructure they own.

Approach: Prepare packages offline, run a local KVM host, connect through supported clients.

Pilot measurement: Installation success, remote path, resource profile, service withdrawal. (Cross-network proof pending).

## 06 · Deployment

Only Linux x86_64 is a host (KVM required); the remaining three platform packages are clients only. Guest defaults: 2 vCPU, 2560 MiB. Offline installation requires prepared system prerequisites and inputs. It does not make internet services offline.

| Platform | Published package size |
|---|---:|
| linux-x86_64 | 566.80 MiB |
| linux-arm64 | 19.28 MiB |
| macos-arm64 | 17.78 MiB |
| windows-x86_64 | 19.58 MiB |

## 07 · Proof & trust

**Published — Four platform packages.** The current release has one host-capable package and three client-only packages. The project checked all nine published files against the verified distribution set.

**Observed in review — Successful PR check.** PR #10 CI completed successfully. The reviewed merge commit differs from the release tag; no run was returned for that exact merge SHA.

**Reported by project — Direct transport round trip.** Windows ↔ WSL: rejection before trust, successful HTTP over direct QUIC and loss of access after withdrawal. One physical host, not two networks.

**Project acceptance — KVM install and upgrade.** The project tested a clean offline installation and an upgrade from beta.6 in a KVM lab. Both ran two noVNC desktops through the panel port. This did not validate physical networks, mobile clients, all egress controls, or production readiness.

## 08 · Proof-led roadmap

### 01 / Now / Make the beta repeatable (Priority)
Verify two-session isolation, outbound deny/expiry, desktop grants, package provenance and failure recovery.

**Gate:** Exact package + KVM acceptance + negative tests

### 02 / Next / Validate the distributed edge (Proposed)
Repeat on independent physical networks; exercise direct and relay paths, withdrawal, client reconnect and a mobile feasibility pilot.

**Gate:** Recorded path, refusal before trust, withdrawal and reconnect

### 03 / Explore / Expand the workload contract (Exploratory)
Explore other AI workloads, disconnected edge operations, cryptographic agility and blockchain administration only against defined boundaries.

**Gate:** Workload-specific isolation, state and policy proof

Exploratory: AI workload diversity, distributed edge, cryptographic agility (no PQC claim), and blockchain administration (no chain runtime or wallet custody claim).

## 09 · Early-access pilot proposal

**01 / Frame the workflow.** Choose a non-critical web workflow, a prepared host, a responsible operator and the allowed destinations.

**02 / Prove the controls.** Test two sessions, deny a destination, approve for five minutes, intervene, withdraw access and verify recovery.

**03 / Measure the outcome.** Collect task success, exception recovery time, policy outcomes, resource footprint and installation effort.

**04 / Decide the next gate.** Compare against agreed thresholds; resolve security, identity, lifecycle and transport gaps before broadening.

Invitation concept only. No public enrollment, pricing, capacity limit, SLA or launch date is asserted.

## Resumen ejecutivo
Quetzal es infraestructura edge de ejecución gobernada para agentes de IA y operadores. Separa el entorno de trabajo, las decisiones de red, el acceso privado por servicio y el estado operativo, en infraestructura autogestionada. La primera carga es un espacio de trabajo de navegador; otras cargas dependen de pruebas equivalentes.

## Method & evidence

70 tracked blobs; 21 Rust files; 14 sampled code files and 5,852 physical lines. These are not coverage or full code LOC. Original evidence is included under `evidence/`; technical dependency names in the annex are retained for traceability, not used as commercial brands. No new repository access or live workload testing was performed for this design revision.
