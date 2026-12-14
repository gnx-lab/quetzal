#!/usr/bin/env python3
"""Validate package versions and plan publication of a tag on main."""

import argparse
import json
import os
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from release_version import ROOT, version


def release_channel(version_number, ref):
    tag = f"v{version_number}"
    if ref != f"refs/tags/{tag}":
        raise ValueError(f"expected refs/tags/{tag}, got {ref}")
    return tag, "-" in version_number


def can_publish(tag, sha, lookup):
    release = lookup(f"releases/tags/{tag}")
    if release is not None:
        if release["draft"]:
            raise ValueError(f"{tag} already has a draft; inspect it before retrying")
        print(f"{tag} is already published; not replacing its artifacts")
        return False

    ref = lookup(f"git/ref/tags/{tag}")
    if ref is None:
        raise ValueError(f"missing tag {tag}")
    obj = ref["object"]
    if obj["type"] == "tag":
        obj = lookup(f"git/tags/{obj['sha']}")["object"]
    if obj["type"] != "commit" or obj["sha"] != sha:
        raise ValueError(f"{tag} already points to another object; refusing to move it")

    main = lookup("git/ref/heads/main")
    if main is None or main["object"]["sha"] != sha:
        raise ValueError(f"{tag} must point to the tip of main")
    return True


def github(path):
    request = Request(
        f"https://api.github.com/repos/{os.environ['GITHUB_REPOSITORY']}/{path}",
        headers={
            "Authorization": f"Bearer {os.environ['GH_TOKEN']}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
        },
    )
    try:
        with urlopen(request, timeout=20) as response:
            return json.load(response)
    except HTTPError as error:
        if error.code == 404:
            return None
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check-version", action="store_true")
    group.add_argument("--plan", action="store_true")
    args = parser.parse_args()
    try:
        release_version = version(ROOT)
        if args.check_version:
            return
        tag, prerelease = release_channel(release_version, os.environ["GITHUB_REF"])
        publish = can_publish(tag, os.environ["GITHUB_SHA"], github)
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"tag={tag}\npublish={str(publish).lower()}\nprerelease={str(prerelease).lower()}\n")
    except (ValueError, OSError, KeyError) as error:
        parser.exit(1, f"release plan: {error}\n")


if __name__ == "__main__":
    main()
