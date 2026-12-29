"""Source integrity checks. No retrieval model or evaluation questions are used."""

import unittest
from collections import Counter

from corpus import build


class CorpusTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sections = {s["section_id"]: s for s in build((11, 12))}

    def test_complete_source(self):
        # Regression counts from the N4950 source, never used to select text.
        self.assertEqual(len(self.sections), 97)
        blocks = [b for s in self.sections.values() for b in s["blocks"]]
        self.assertEqual(Counter(b["kind"] for b in blocks),
                         {"para": 471, "grammar": 11, "footnote": 23})
        self.assertTrue(all(b["text"].strip() for b in blocks))
        self.assertEqual(self.sections["11"]["page"], 267)
        self.assertEqual(self.sections["12"]["page"], 329)

    def test_hierarchy_and_links(self):
        for sid, section in self.sections.items():
            parent = section["parent_id"]
            if parent:
                self.assertIn(sid, self.sections[parent]["children"])
            self.assertTrue(section["blocks"] or section["children"])
            self.assertTrue(set(section["internal_refs"]) <= self.sections.keys())
            self.assertTrue(set(section["external_refs"]).isdisjoint(self.sections))
        example = self.sections["12.2.1"]
        self.assertIn("11.8", example["internal_refs"])
        self.assertIn("9.4", example["external_refs"])

    def test_selection_does_not_change_text(self):
        smaller = {s["section_id"]: s for s in build((12,))}
        for sid, section in smaller.items():
            self.assertEqual(self.sections[sid]["blocks"], section["blocks"])
        self.assertIn("11.8", smaller["12.2.1"]["external_refs"])

    def test_independent_selection(self):
        other = build((10, 13))
        roots = [s["title"] for s in other if not s["parent_id"]]
        self.assertEqual(roots, ["Modules", "Templates"])
        self.assertTrue(self.sections.keys().isdisjoint(s["section_id"] for s in other))


if __name__ == "__main__":
    unittest.main()
