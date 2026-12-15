"""Deterministic, deny-by-default outbound domain policy."""

from collections.abc import Set
from typing import Literal


def normalize_host(host: str) -> str:
    return host.strip().rstrip(".").lower()


def decision(host: str, allowed_hosts: Set[str]) -> Literal["allow_once", "deny"]:
    """Decide by host only, matching the proxy's temporary approval scope."""
    return "allow_once" if normalize_host(host) in allowed_hosts else "deny"
