#!/usr/bin/env python3
import runpy
from pathlib import Path
import unittest

plan = runpy.run_path(str(Path(__file__).with_name("release-plan.py")))


class ReleasePlanTests(unittest.TestCase):
    tag = "v0.1.0-beta.1"
    sha = "a" * 40

    def lookup(self, entries=None):
        refs = {
            "git/ref/heads/main": {"object": {"sha": self.sha}},
            f"git/ref/tags/{self.tag}": {"object": {"type": "commit", "sha": self.sha}},
        }
        refs.update(entries or {})
        return refs.get

    def test_only_stable_tags_get_latest(self):
        for version, preview in (("0.1.0", False), ("0.1.0-beta.1", True), ("0.1.0-rc.1", True)):
            tag = f"v{version}"
            self.assertEqual(plan["release_channel"](version, f"refs/tags/{tag}"), (tag, preview))

    def test_wrong_version_or_branch_cannot_publish(self):
        for ref in ("refs/heads/main", "refs/heads/v0.1.0", "refs/tags/v0.2.0"):
            with self.assertRaisesRegex(ValueError, "expected refs/tags"):
                plan["release_channel"]("0.1.0", ref)

    def test_missing_tag_cannot_publish(self):
        lookup = self.lookup({f"git/ref/tags/{self.tag}": None})
        with self.assertRaisesRegex(ValueError, "missing tag"):
            plan["can_publish"](self.tag, self.sha, lookup)

    def test_new_version_on_main_can_publish(self):
        self.assertTrue(plan["can_publish"](self.tag, self.sha, self.lookup()))

    def test_published_release_is_not_overwritten(self):
        lookup = self.lookup({f"releases/tags/{self.tag}": {"draft": False}})
        self.assertFalse(plan["can_publish"](self.tag, self.sha, lookup))

    def test_existing_draft_requires_review(self):
        lookup = self.lookup({f"releases/tags/{self.tag}": {"draft": True}})
        with self.assertRaisesRegex(ValueError, "already has a draft"):
            plan["can_publish"](self.tag, self.sha, lookup)

    def test_stale_main_run_does_not_publish(self):
        lookup = self.lookup({"git/ref/heads/main": {"object": {"sha": "b" * 40}}})
        with self.assertRaisesRegex(ValueError, "tip of main"):
            plan["can_publish"](self.tag, self.sha, lookup)

    def test_existing_tag_must_match_commit(self):
        ref = f"git/ref/tags/{self.tag}"
        lookup = self.lookup({ref: {"object": {"type": "commit", "sha": "b" * 40}}})
        with self.assertRaisesRegex(ValueError, "refusing to move it"):
            plan["can_publish"](self.tag, self.sha, lookup)
        lookup = self.lookup({
            ref: {"object": {"type": "tag", "sha": "c" * 40}},
            f"git/tags/{'c' * 40}": {"object": {"type": "commit", "sha": self.sha}},
        })
        self.assertTrue(plan["can_publish"](self.tag, self.sha, lookup))


if __name__ == "__main__":
    unittest.main()
