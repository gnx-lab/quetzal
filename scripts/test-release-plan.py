#!/usr/bin/env python3
import runpy
from pathlib import Path
import unittest

plan = runpy.run_path(str(Path(__file__).with_name("release-plan.py")))


class ReleasePlanTests(unittest.TestCase):
    tag = "v0.0.3-beta"
    sha = "a" * 40

    def lookup(self, entries=None):
        refs = {"git/ref/heads/main": {"object": {"sha": self.sha}}}
        refs.update(entries or {})
        return refs.get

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
        self.assertFalse(plan["can_publish"](self.tag, "b" * 40, self.lookup()))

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
