#!/usr/bin/env python3

import csv
import json
from pathlib import Path
import tempfile
import unittest

import evidence_index


FIELDS = [
    "Claim ID", "Assessment", "Subject or opening words", "Evidence and edit",
    "File", "Line", "Permanent manuscript link", "Passage in context",
    "Unretrieved original links in this row", *evidence_index.SOURCE_COLUMNS,
]


class EvidenceIndexTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        (self.root / "chapters").mkdir()
        (self.root / "docs").mkdir()
        self.manuscript = self.root / "chapters" / "08-test.md"
        self.manuscript.write_text(
            "- Bullet claim\nMoved claim\nFirst sentence. Additional context\nCurrent wording\nNo source claim\nBad source claim\n",
            encoding="utf-8",
        )
        self.csv = self.root / "docs" / "evidence.csv"

    def tearDown(self):
        self.temp.cleanup()

    def row(self, claim_id, line, passage, source=""):
        row = {field: "" for field in FIELDS}
        row.update({
            "Claim ID": claim_id, "Assessment": "Report", "Subject or opening words": "Subject",
            "Evidence and edit": "Evidence", "File": "chapters/08-test.md", "Line": str(line),
            "Passage in context": passage, "Source or lead 1": source,
        })
        return row

    def write_rows(self, rows):
        with self.csv.open("w", encoding="utf-8", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=FIELDS)
            writer.writeheader()
            writer.writerows(rows)

    def test_index_distinguishes_bound_moved_partial_and_stale(self):
        self.write_rows([
            self.row("8.1", 1, "• Bullet claim", "https://example.com/one"),
            self.row("8.2", 99, "Moved claim", "https://example.com/two"),
            self.row("8.3", 3, "First sentence. Additional context plus old", "https://example.com/three"),
            self.row("8.4", 4, "Old wording", "https://example.com/four"),
            self.row("8.5", 5, "No source claim"),
            self.row("8.6", 6, "Bad source claim", "not a URL"),
        ])
        index = evidence_index.build_index(self.csv, "08", self.root)
        self.assertEqual([c["binding"] for c in index["claims"]],
                         ["bound", "moved", "partial", "stale", "bound", "bound"])
        self.assertEqual(index["claims"][1]["matched_line"], 2)
        self.assertEqual(index["summary"]["bindings"],
                         {"bound": 3, "moved": 1, "partial": 1, "stale": 1})
        self.assertEqual(index["summary"]["claims_without_sources"], 2)
        self.assertEqual(index["summary"]["invalid_source_urls"], 1)
        self.assertIn("no sources were retrieved", index["scope"])

    def test_duplicate_claim_ids_are_rejected(self):
        self.write_rows([self.row("8.1", 1, "Bullet claim"), self.row("8.1", 2, "Moved claim")])
        with self.assertRaisesRegex(ValueError, "duplicate Claim ID"):
            evidence_index.build_index(self.csv, "08", self.root)

    def test_missing_columns_and_empty_chapter_are_rejected(self):
        self.csv.write_text("Claim ID\n8.1\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "lacks columns"):
            evidence_index.build_index(self.csv, "08", self.root)
        other = self.row("9.1", 1, "Bullet claim")
        other["File"] = "chapters/09-other.md"
        self.write_rows([other])
        with self.assertRaisesRegex(ValueError, "no evidence rows"):
            evidence_index.build_index(self.csv, "08", self.root)

    def test_html_is_semantic_and_escapes_manuscript_content(self):
        self.manuscript.write_text("<script>alert(1)</script>\n", encoding="utf-8")
        self.write_rows([self.row("8.<1", 1, "<script>alert(1)</script>", "https://example.com/?a=1&b=2")])
        index = evidence_index.build_index(self.csv, "08", self.root)
        page = evidence_index.render_html(index)
        self.assertIn("<details", page)
        self.assertIn("&lt;script&gt;", page)
        self.assertNotIn("<script>alert(1)</script>", page)
        self.assertIn("https://example.com/?a=1&amp;b=2", page)
        json.dumps(index)  # the same index must be JSON serializable


if __name__ == "__main__":
    unittest.main()
