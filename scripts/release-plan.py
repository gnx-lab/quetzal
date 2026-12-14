#!/usr/bin/env python3
"""Check a version branch or decide whether a main commit can be released."""

import argparse
import json
import os
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from release_version import ROOT, version


def can_publish(tag, sha, lookup):
    release = lookup(f"releases/tags/{tag}")
    if release is not None:
        if release["draft"]:
            raise ValueError(f"{tag} already has a draft; inspect it before retrying")
        print(f"{tag} is already published; not replacing its artifacts")
        return False

    ref = lookup(f"git/ref/tags/{tag}")
    if ref is not None:
        obj = ref["object"]
        if obj["type"] == "tag":
            obj = lookup(f"git/tags/{obj['sha']}")["object"]
        if obj["type"] != "commit" or obj["sha"] != sha:
            raise ValueError(f"{tag} already points to another object; refusing to move it")

    main = lookup("git/ref/heads/main")
    if main is None or main["object"]["sha"] != sha:
        print(f"{sha} is no longer the tip of main; not publishing a stale release")
        return False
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
    group.add_argument("--check-branch", metavar="BRANCH")
    group.add_argument("--plan", action="store_true")
    args = parser.parse_args()
    try:
        release_version = version(ROOT)
        if args.check_branch is not None:
            if args.check_branch != release_version:
                raise ValueError(f"use branch {release_version!r}, not {args.check_branch!r}")
            return
        if os.environ["GITHUB_REF"] != "refs/heads/main":
            raise ValueError("only main can publish a release")
        tag = f"v{release_version}"
        publish = can_publish(tag, os.environ["GITHUB_SHA"], github)
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"tag={tag}\npublish={'true' if publish else 'false'}\n")
    except (ValueError, OSError, KeyError) as error:
        parser.exit(1, f"release plan: {error}\n")


if __name__ == "__main__":
    main()
