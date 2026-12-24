#!/usr/bin/env python3
"""tools/get_nyx.py: the lock file, the download (from a local folder that stands in for GitHub), hashes and versions.
python tests/test_get_nyx.py"""
import hashlib, os, shutil, subprocess, sys, tempfile, unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOOL = os.path.join(ROOT, "tools", "get_nyx.py")

NYX_OLD = '__version__ = "3.1.0"\nprint("old")\n'
NYX_NEW = '__version__ = "3.2.0"\nprint("new")\n'
BUILD = "print('build')\n"


class GetNyx(unittest.TestCase):
    def setUp(self):
        self.base = tempfile.mkdtemp(prefix="raw-")               # stands in for raw.githubusercontent.com
        self.project = tempfile.mkdtemp(prefix="project-")        # a copy of the tool and the lock
        os.makedirs(os.path.join(self.project, "tools"))
        shutil.copy(TOOL, os.path.join(self.project, "tools", "get_nyx.py"))
        self.lock("repo = me/nyx\nref = main\nmin_version = 3.2.0\n")
        self.publish("main", NYX_NEW)

    def lock(self, text):
        with open(os.path.join(self.project, "nyx.lock"), "w", encoding="utf-8") as f:
            f.write(text)

    def publish(self, ref, nyx_text):
        folder = os.path.join(self.base, "me", "nyx", ref)
        os.makedirs(folder, exist_ok=True)
        for name, text in (("nyx.py", nyx_text), ("build.py", BUILD)):
            with open(os.path.join(folder, name), "w", encoding="utf-8") as f:
                f.write(text)

    def run_tool(self, *args, **env):
        environment = dict(os.environ, NYX_RAW_BASE="file://" + self.base, **env)
        environment.pop("NYX_TOKEN", None)
        return subprocess.run([sys.executable, os.path.join(self.project, "tools", "get_nyx.py"), *args], capture_output=True, text=True,
                              env=environment, timeout=60)

    def read(self, name):
        with open(os.path.join(self.project, name), encoding="utf-8") as f:
            return f.read()

    def test_downloads_both_files(self):
        r = self.run_tool()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.read("nyx.py"), NYX_NEW)
        self.assertEqual(self.read("build.py"), BUILD)

    def test_does_nothing_when_the_files_are_there(self):
        self.run_tool()
        self.publish("main", NYX_NEW + "# changed upstream\n")
        r = self.run_tool()
        self.assertIn("are there", r.stdout)
        self.assertEqual(self.read("nyx.py"), NYX_NEW)           # kept: updating is a decision (--force)
        self.run_tool("--force")
        self.assertIn("changed upstream", self.read("nyx.py"))

    def test_refuses_a_nyx_that_is_too_old(self):
        self.publish("main", NYX_OLD)
        r = self.run_tool()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("older than 3.2.0", r.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.project, "nyx.py")))

    def test_pin_writes_hashes_and_checks_them(self):
        ref = "a" * 40
        self.publish(ref, NYX_NEW)
        r = self.run_tool("--pin", "--ref", ref)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        lock = self.read("nyx.lock")
        self.assertIn("ref = " + ref, lock)
        self.assertIn("sha256:nyx.py = " + hashlib.sha256(NYX_NEW.encode()).hexdigest(), lock)
        self.assertIn("min_version = 3.2.0", lock)
        self.assertEqual(self.run_tool("--check").returncode, 0)
        with open(os.path.join(self.project, "nyx.py"), "a", encoding="utf-8") as f:     # somebody edits the downloaded file
            f.write("# edited\n")
        r = self.run_tool("--check")
        self.assertEqual(r.returncode, 1)
        self.assertIn("nyx.py does not match nyx.lock", r.stdout)
        r = self.run_tool()                                       # a plain run repairs it from the pinned commit
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.read("nyx.py"), NYX_NEW)

    def test_a_download_that_does_not_match_the_pin_is_rejected(self):
        ref = "b" * 40
        self.publish(ref, NYX_NEW)
        self.run_tool("--pin", "--ref", ref)
        os.remove(os.path.join(self.project, "nyx.py"))
        self.publish(ref, NYX_NEW + "# tampered\n")
        r = self.run_tool()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("does not match the hash", r.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.project, "nyx.py")))

    def test_missing_file_is_a_clear_error(self):
        os.remove(os.path.join(self.base, "me", "nyx", "main", "build.py"))
        r = self.run_tool()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("could not download", r.stderr)

    def test_the_lock_of_this_repository_is_sane(self):
        with open(os.path.join(ROOT, "nyx.lock"), encoding="utf-8") as f:
            text = f.read()
        self.assertIn("repo = baeumann/nyx", text)
        self.assertRegex(text, r"(?m)^ref = \S+$")
        self.assertRegex(text, r"(?m)^min_version = \d+\.\d+\.\d+$")


if __name__ == "__main__":
    unittest.main(verbosity=2)
