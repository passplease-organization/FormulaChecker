"""Offline release maintenance checks. Never call GitHub."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from scripts import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        root = Path(__file__).resolve().parents[1] / "target"
        root.mkdir(exist_ok=True)
        temp = tempfile.TemporaryDirectory(dir=root)
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.sha = "a" * 40
        self.info = dict(id=42, name="old", body="Manual notes / 手写说明",
                         draft=False, prerelease=True, tag_name="v1.0", assets=[])
        self.names = ["fcheck-0.6.0-source.zip", "fcheck-0.6.0-x86_64-unknown-linux-gnu.tar.gz",
                      "fcheck-0.6.0-x86_64-pc-windows-msvc.zip", "SHA256SUMS"]
        for arch in ("amd64", "arm64"):
            self.names.extend([f"fcheck_0.6.0_{arch}.deb", f"fcheck-0.6.0-{arch}.AppImage"])
        for name in self.names:
            (self.folder / name).write_bytes(b"tested")
        self.writes = []
        stub = patch.object(release, "gh", self.fake_gh)
        stub.start()
        self.addCleanup(stub.stop)

    def fake_gh(self, *args, data=None):
        if args[0] == "api" and "/commits/" in args[1]:
            return self.sha
        if args[0] == "api" and "/releases/tags/" in args[1]:
            return json.dumps(self.info)
        if args[0] == "api" and args[1].endswith("/generate-notes"):
            return json.dumps({"body": "Fix branch handling (#24)"})
        self.writes.append((args, data))

    def publish(self, **kwargs):
        release.publish("owner/repo", self.info["tag_name"], self.sha, "0.6.0",
                        self.folder, **kwargs)

    def test_arbitrary_release_labels(self):
        for tag in ["v1.0", "test", "preview/build-12", "v99.99.99"]:
            self.info["tag_name"] = tag
            self.writes.clear()
            self.publish()
            self.assertEqual(len(self.writes), 9)
            args, data = self.writes[-1]
            self.assertIn("PATCH", args)
            self.assertEqual(set(data), {"name", "body"})
            self.assertEqual(data["name"], "fcheck 0.6.0")
            self.assertIn("手写说明", data["body"])
            self.assertIn("Fix branch handling (#24)", data["body"])
            self.assertEqual(Path(self.writes[-2][0][-1]).name, "SHA256SUMS")
            self.assertEqual(self.writes[-2][0][-2], tag)

    def test_update_preserves_custom_text_and_assets(self):
        self.info["body"] = f"before\n{release.BEGIN}obsolete{release.END}\nafter"
        digest = "sha256:" + hashlib.sha256(b"tested").hexdigest()
        self.info["assets"] = [dict(name=n, digest=digest) for n in self.names]
        self.info["assets"].append(dict(name="manual.pdf"))
        self.publish()
        self.assertEqual(len(self.writes), 1)
        data = self.writes[0][1]
        self.assertTrue(data["body"].startswith("before\n"))
        self.assertTrue(data["body"].endswith("\nafter"))
        self.assertNotIn("obsolete", data["body"])
        self.info.update(data)
        self.writes.clear()
        self.publish()
        self.assertEqual(self.writes, [])
        self.info["assets"][0]["digest"] = "sha256:old"
        self.info["assets"].pop(1)
        self.publish()
        self.assertEqual(len(self.writes), 2)
        self.assertEqual(sum("--clobber" in a for a, _ in self.writes), 1)

    def test_new_release_uses_executable_version(self):
        with patch.object(release, "release_info", return_value=None):
            with self.assertRaises(RuntimeError):
                self.publish()
            self.publish(create=True)
        args, _ = self.writes[0]
        self.assertEqual(args[:2], ("release", "create"))
        self.assertIn("--verify-tag", args)
        self.assertIn("fcheck 0.6.0", args)

    def test_rejects_moved_tag_draft_and_damaged_markers(self):
        with self.assertRaises(RuntimeError):
            release.publish("owner/repo", "v1.0", "b" * 40, "0.6.0", self.folder)
        self.info["draft"] = True
        with self.assertRaises(RuntimeError):
            self.publish()
        self.info.update(draft=False, body=release.BEGIN)
        with self.assertRaises(ValueError):
            self.publish()
        self.assertEqual(self.writes, [])

    def test_macos_upload_is_independent(self):
        self.info["assets"] = [dict(name="SHA256SUMS")]
        name = "fcheck-0.6.0-aarch64-apple-darwin.tar.gz"
        for suffix in ("", ".sha256"):
            (self.folder / (name + suffix)).write_bytes(b"tested")
        self.publish(macos=True)
        self.assertEqual([Path(a[-1]).name for a, _ in self.writes], [name, name + ".sha256"])
