"""Keep both language editions and their runnable examples in sync."""
from pathlib import Path
import re
import unittest

from fcheck import check

ROOT = Path(__file__).resolve().parents[1]


class Documentation(unittest.TestCase):
    def test_language_pairs_and_links(self):
        for stem in ("README", "docs/usage", "docs/design", "docs/writing-standard"):
            en, zh = [ROOT / (stem + suffix) for suffix in (".md", ".zh-CN.md")]
            for doc, counterpart in ((en, zh), (zh, en)):
                text = doc.read_text(encoding="utf-8")
                links = re.findall(r"\]\(([^)]+)\)", text)
                self.assertIn(counterpart.name, links)
                for link in links:
                    if "://" not in link and not link.startswith("#"):
                        path = doc.parent / link.split("#")[0]
                        self.assertTrue(path.exists(), f"{doc.name} -> {link}")

    def test_writing_examples(self):
        for name in ("writing-standard.md", "writing-standard.zh-CN.md"):
            text = (ROOT / "docs" / name).read_text(encoding="utf-8")
            conditions, proof = re.findall(r"~~~markdown\n(.*?)\n~~~", text, re.S)
            result = check(conditions, proof)
            self.assertEqual(result["status"], "VERIFIED", result.get("first_error"))
