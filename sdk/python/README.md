# gnxbox (Python SDK)

Zero-dependency Python client for [Gnxbox](../../apps/browser-host/README.md) Firecracker browser microVMs.

```bash
pip install -e sdk/python
```

```python
from gnxbox import GnxboxClient

client = GnxboxClient("http://127.0.0.1:18085", token="...")
with client.session("research", allow=["*.wikipedia.org"], ask_mode=True) as box:
    box.on_domain_request(lambda req: "allow_once" if "wikimedia" in req.host else "deny")
    print(box.vnc_url, box.mcp_url)
```
