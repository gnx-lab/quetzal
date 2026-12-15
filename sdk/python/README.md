# gnxbox (Python SDK)

Zero-dependency Python client for [Gnxbox](../../apps/runtime/README.md) Firecracker browser microVMs.

```bash
pip install -e sdk/python
```

```python
from gnxbox import GnxboxClient

client = GnxboxClient("http://127.0.0.1:18085", token="...")
for session in client.list_sessions():
    print(session["name"])
```

For a runnable ask-mode integration, see the [domain approval workflow](../../workflows/egress-control/domain-approval/README.md). It applies an explicit hostname policy to a fresh lab session.
