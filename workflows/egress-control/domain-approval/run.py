"""Apply an explicit domain approval policy in a new Gnxbox lab session."""

import argparse
import os
import re
import uuid
from ipaddress import ip_address
from time import sleep

from gnxbox import GnxboxClient

from policy import decision, normalize_host

DNS_LABEL = re.compile(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?")


def parse_host(value: str) -> str:
    host = normalize_host(value)
    if len(host) > 253 or not all(DNS_LABEL.fullmatch(label) for label in host.split(".")):
        raise argparse.ArgumentTypeError("expected a hostname, not a URL, port, or wildcard")
    try:
        ip_address(host)
    except ValueError:
        return host
    raise argparse.ArgumentTypeError("expected a hostname, not an IP address")


def run(client: GnxboxClient, allowed_hosts: frozenset[str]) -> None:
    name = "approval-" + uuid.uuid4().hex[:15]  # Session names are limited to 24 characters.
    print(f"Creating session: {name}", flush=True)
    # The SDK context manager may reuse and reconfigure a session. Use the
    # create-only endpoint, and do not start or stop anything if creation fails.
    client._request(
        "POST",
        "/sessions",
        {
            "name": name,
            "start_url": "about:blank",
            "auto_start": False,
            "ask_mode": True,
            "allowlist": "\n",
        },
    )
    box = client.session(name, create_if_missing=False)
    try:
        box.start()
        print(f"noVNC: {box.vnc_url}\nMCP: {box.mcp_url}\nPress Ctrl+C to stop.", flush=True)
        while True:
            for request in box.list_requests()["pending"]:
                action = decision(request["host"], allowed_hosts)
                box.resolve_request(request["id"], action)
                print(f"{request['id']} {request['host']}: {action}", flush=True)
            sleep(0.5)
    finally:
        box.stop()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", default=os.environ.get("GNXBOX_URL", "http://127.0.0.1:18085"))
    parser.add_argument(
        "--allow-host", action="append", type=parse_host, required=True, metavar="HOST",
        help="exact hostname eligible for temporary approval (repeat for multiple hosts)",
    )
    args = parser.parse_args()
    token = os.environ.get("GNXBOX_API_TOKEN")
    if not token:
        parser.error("set GNXBOX_API_TOKEN in your environment")
    try:
        run(GnxboxClient(args.url, token), frozenset(args.allow_host))
    except KeyboardInterrupt:
        return 130
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
