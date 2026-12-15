import unittest

from policy import decision


class PolicyTests(unittest.TestCase):
    def test_only_exact_configured_hosts_are_temporarily_approved(self):
        allowed = frozenset({"www.wikipedia.org", "upload.wikimedia.org"})
        for host in ("WWW.WIKIPEDIA.ORG.", "upload.wikimedia.org"):
            with self.subTest(host=host):
                self.assertEqual(decision(host, allowed), "allow_once")
        for host in ("wikipedia.org", "en.wikipedia.org", "www.wikipedia.org.evil.test", ""):
            with self.subTest(host=host):
                self.assertEqual(decision(host, allowed), "deny")
