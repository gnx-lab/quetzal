# Domain approval

This lab workflow demonstrates Quetzal's built-in ask mode. It is not an independent security boundary or a production policy.

Run it from the repository root with Python 3.10+ and an authorized [Gnxbox host](../../../apps/runtime/README.md) with KVM, the built-in proxy, and an installed browser template:

```sh
python -m pip install -e sdk/python
# Set GNXBOX_API_TOKEN securely in your environment before running.
python workflows/egress-control/domain-approval/run.py \
  --allow-host www.wikipedia.org --allow-host upload.wikimedia.org
```

The API defaults to `http://127.0.0.1:18085`. Set `GNXBOX_URL` or pass `--url` if needed; use a local, forwarded, or otherwise secured connection. The runner creates a new, randomly named session with an empty persistent allowlist and ask mode enabled. Use its noVNC URL (or open the session from the host panel) and navigate from the blank page. A name conflict fails rather than reusing the session. Press **Ctrl+C** to stop the session. API errors terminate the runner visibly, and the runner attempts to stop the session it created. Its disk remains on the host for explicit cleanup.

Each `--allow-host` names one exact hostname, case-insensitive and with an optional trailing dot. Use punycode for internationalized names; wildcards, URLs, ports, and IP addresses are not accepted. The runner sends `allow_once` for a listed host and `deny` for anything else. It adds no permanent allow rules. A site that needs more hosts may not render fully.

The proxy groups pending connections by host. Despite its name, `allow_once` releases the pending group and temporarily approves that host for **300 seconds**. It is not limited to a single connection or to the port displayed on the request. Other proxy and runtime restrictions still apply.

## Offline tests

```sh
python -m unittest discover -s workflows/egress-control/domain-approval -p 'test_*.py'
```

The tests exercise exact-host decisions, the SDK error path, and refusal to reuse a session. They do not require a network, KVM, or live credentials and do not establish live proxy enforcement.
