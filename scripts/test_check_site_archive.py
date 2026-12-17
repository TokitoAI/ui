#!/usr/bin/env python3
"""Self-tests for check-site-archive.py: a clean archive passes, and each member the deploy host
refuses is reported."""
import importlib.util
import io
import os
import tarfile
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_site_archive", os.path.join(HERE, "check-site-archive.py"))
check_site_archive = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_site_archive)


def archive(members):
    """Write a tar.gz holding `members`, a list of (name, type, mode, uid)."""
    handle, path = tempfile.mkstemp(suffix=".tar.gz")
    os.close(handle)
    with tarfile.open(path, "w:gz") as tar:
        for name, kind, mode, uid in members:
            info = tarfile.TarInfo(name)
            info.type, info.mode, info.uid, info.gid = kind, mode, uid, 0
            if kind == tarfile.REGTYPE:
                data = b"x"
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
            else:
                if kind in (tarfile.SYMTYPE, tarfile.LNKTYPE):
                    info.linkname = "index.html"
                tar.addfile(info)
    return path


GOOD = [(".", tarfile.DIRTYPE, 0o755, 0), ("index.html", tarfile.REGTYPE, 0o644, 0)]


class Archive(unittest.TestCase):
    def check(self, members):
        path = archive(members)
        self.addCleanup(os.remove, path)
        return check_site_archive.problems(path)

    def test_a_clean_archive_passes(self):
        self.assertEqual(self.check(GOOD), [])

    def test_a_symlink_is_reported(self):
        found = self.check(GOOD + [("link.html", tarfile.SYMTYPE, 0o777, 0)])
        self.assertEqual(len(found), 1)
        self.assertIn("symlink", found[0])

    def test_a_hard_link_is_reported(self):
        self.assertIn("hard link", self.check(GOOD + [("copy.html", tarfile.LNKTYPE, 0o644, 0)])[0])

    def test_a_device_is_reported(self):
        self.assertEqual(len(self.check(GOOD + [("dev", tarfile.CHRTYPE, 0o644, 0)])), 1)

    def test_a_setuid_file_is_reported(self):
        self.assertIn("setuid", self.check(GOOD + [("run", tarfile.REGTYPE, 0o4755, 0)])[0])

    def test_a_setgid_file_is_reported(self):
        self.assertEqual(len(self.check(GOOD + [("run", tarfile.REGTYPE, 0o2755, 0)])), 1)

    def test_a_sticky_directory_is_reported(self):
        self.assertEqual(len(self.check(GOOD + [("tmp", tarfile.DIRTYPE, 0o1777, 0)])), 1)

    def test_a_foreign_owner_is_reported(self):
        self.assertIn("owned by", self.check(GOOD + [("a.js", tarfile.REGTYPE, 0o644, 1000)])[0])

    def test_an_absolute_name_is_reported(self):
        self.assertIn("absolute", self.check(GOOD + [("/etc/passwd", tarfile.REGTYPE, 0o644, 0)])[0])

    def test_a_dot_dot_name_is_reported(self):
        self.assertEqual(len(self.check(GOOD + [("assets/../../x", tarfile.REGTYPE, 0o644, 0)])), 1)

    def test_a_name_that_ends_in_dot_dot_is_reported(self):
        self.assertEqual(len(self.check(GOOD + [("assets/..", tarfile.DIRTYPE, 0o755, 0)])), 1)

    def test_a_dotted_file_name_is_not_reported(self):
        self.assertEqual(self.check(GOOD + [("a..b.js", tarfile.REGTYPE, 0o644, 0)]), [])

    def test_a_newline_in_a_name_is_reported(self):
        self.assertIn("newline", self.check(GOOD + [("a\nb.js", tarfile.REGTYPE, 0o644, 0)])[0])

    def test_a_nul_in_a_name_is_reported(self):
        # tar stores names as NUL-terminated fields, so a NUL can only arrive in a crafted member
        # object; the check still has to refuse it.
        info = tarfile.TarInfo("a\0b.js")
        self.assertIn("\0", info.name)
        self.assertTrue(check_site_archive.holds_control(info.name))


if __name__ == "__main__":
    unittest.main()
