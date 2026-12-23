#!/usr/bin/env python3
"""Build and validate a claim-level evidence index for one manuscript chapter.

This checks manuscript bindings and URL syntax only. It does not retrieve sources
or decide whether a source supports a claim.
"""

import argparse
import csv
import html
import json
from pathlib import Path
import re
import sys
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CSV = ROOT / "docs" / "Claude-evidence.csv"
SOURCE_COLUMNS = [f"Source or lead {n}" for n in range(1, 6)]
REQUIRED_COLUMNS = {
    "Claim ID", "Assessment", "Subject or opening words", "Evidence and edit",
    "File", "Line", "Passage in context", *SOURCE_COLUMNS,
}
URL_RE = re.compile(r"https?://[^\s;]+")


def normalize_markup(text):
    """Normalize layout-only bullet and whitespace differences, not wording."""
    text = unicodedata.normalize("NFKC", text).replace("\u2022", "-")
    text = re.sub(r"^\s*[-*+]\s+", "- ", text)
    return re.sub(r"\s+", " ", text).strip()


def source_urls(row):
    values = [row.get(column, "") for column in SOURCE_COLUMNS]
    values.append(row.get("Unretrieved original links in this row", ""))
    urls = []
    for value in values:
        urls.extend(URL_RE.findall(value or ""))
    return [url.rstrip(".,)") for url in urls]


def binding_for(row, lines):
    """Return bound, moved, partial, or stale plus the matched line if known."""
    try:
        line_number = int(row["Line"])
    except (TypeError, ValueError):
        return {"status": "stale", "line": None, "reason": "invalid CSV line number"}
    passage = normalize_markup(row["Passage in context"])
    if not passage:
        return {"status": "stale", "line": line_number, "reason": "empty recorded passage"}
    normalized = [normalize_markup(line) for line in lines]
    current = normalized[line_number - 1] if 1 <= line_number <= len(normalized) else ""

    def classify(candidate):
        if passage and passage in candidate:
            return "bound"
        if candidate and candidate in passage:
            return "partial"
        return None

    status = classify(current)
    if status:
        return {"status": status, "line": line_number, "reason": ""}
    for number, candidate in enumerate(normalized, 1):
        status = classify(candidate)
        if status:
            return {"status": "moved" if status == "bound" else "partial",
                    "line": number, "reason": f"recorded line was {line_number}"}
    return {"status": "stale", "line": line_number, "reason": "passage not found in chapter"}


def build_index(csv_path, chapter, root=ROOT):
    chapter = str(chapter).zfill(2)
    suffix = f"chapters/{chapter}-"
    with Path(csv_path).open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.DictReader(stream)
        missing = REQUIRED_COLUMNS - set(reader.fieldnames or [])
        if missing:
            raise ValueError("evidence CSV lacks columns: " + ", ".join(sorted(missing)))
        rows = list(reader)
    ids = [row["Claim ID"] for row in rows]
    if len(ids) != len(set(ids)):
        raise ValueError("duplicate Claim ID in evidence CSV")
    selected = [row for row in rows if row["File"].startswith(suffix) and row["File"].endswith(".md")]
    if not selected:
        raise ValueError(f"no evidence rows for chapter {chapter}")

    claims = []
    for row in selected:
        manuscript = root / row["File"]
        lines = manuscript.read_text(encoding="utf-8").splitlines()
        binding = binding_for(row, lines)
        urls = source_urls(row)
        invalid_urls = [value for column in [*SOURCE_COLUMNS, "Unretrieved original links in this row"]
                        if (value := row.get(column, "")).strip() and not URL_RE.search(value)]
        claims.append({
            "id": row["Claim ID"],
            "assessment": row["Assessment"],
            "subject": row["Subject or opening words"],
            "evidence": row["Evidence and edit"],
            "file": row["File"],
            "recorded_line": int(row["Line"]),
            "matched_line": binding["line"],
            "binding": binding["status"],
            "binding_note": binding["reason"],
            "passage": row["Passage in context"],
            "sources": urls,
            "source_count": len(urls),
            "invalid_urls": invalid_urls,
            "permanent_manuscript_link": row.get("Permanent manuscript link", ""),
        })
    counts = {status: sum(c["binding"] == status for c in claims)
              for status in ("bound", "moved", "partial", "stale")}
    return {
        "format": "claim-evidence-index-v1",
        "chapter": chapter,
        "claims": claims,
        "summary": {
            "claims": len(claims), "bindings": counts,
            "assessments": {name: sum(c["assessment"] == name for c in claims)
                            for name in sorted({c["assessment"] for c in claims})},
            "claims_without_sources": sum(c["source_count"] == 0 for c in claims),
            "invalid_source_urls": sum(len(c["invalid_urls"]) for c in claims),
        },
        "scope": "Manuscript binding and URL syntax only; no sources were retrieved or assessed.",
    }


def render_html(index):
    summary = index["summary"]
    rows = []
    for claim in index["claims"]:
        sources = "".join(f'<li><a href="{html.escape(url, quote=True)}">{html.escape(url)}</a></li>'
                          for url in claim["sources"]) or "<li>No source URL recorded</li>"
        rows.append(f'''<details class="claim {claim["binding"]}" id="claim-{html.escape(claim["id"], quote=True)}">
<summary><strong>{html.escape(claim["id"])}</strong> · {html.escape(claim["assessment"])} · {claim["binding"]} · line {claim["recorded_line"]}</summary>
<p>{html.escape(claim["subject"])}</p><p>{html.escape(claim["evidence"])}</p>
<blockquote>{html.escape(claim["passage"])}</blockquote>
<p>Binding: {claim["binding"]}{("; " + html.escape(claim["binding_note"])) if claim["binding_note"] else ""}.</p>
<ul>{sources}</ul></details>''')
    bindings = ", ".join(f"{key}: {value}" for key, value in summary["bindings"].items())
    return f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Chapter {index["chapter"]} claim evidence index</title>
<style>body{{max-width:70rem;margin:2rem auto;padding:0 1rem;font:16px/1.5 system-ui,sans-serif}}details{{border:1px solid #ccc;padding:.7rem;margin:.7rem 0}}summary{{cursor:pointer}}.stale{{border-color:#a00}}.partial,.moved{{border-color:#a60}}blockquote{{border-left:3px solid #ccc;margin-left:0;padding-left:1rem}}</style>
</head><body><h1>Chapter {index["chapter"]} claim evidence index</h1>
<p>{summary["claims"]} claims. Bindings: {bindings}. Claims without sources: {summary["claims_without_sources"]}.</p>
<p><strong>Scope:</strong> {html.escape(index["scope"])}</p>
{''.join(rows)}</body></html>\n'''


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", type=Path, default=DEFAULT_CSV)
    parser.add_argument("--chapter", default="08")
    parser.add_argument("--html", type=Path, default=ROOT / "docs" / "chapter-08-evidence.html")
    parser.add_argument("--json", type=Path, default=ROOT / "docs" / "chapter-08-evidence.json")
    parser.add_argument("--check", action="store_true", help="exit 1 for moved, partial, or stale bindings")
    args = parser.parse_args(argv)
    try:
        index = build_index(args.csv, args.chapter)
        args.html.write_text(render_html(index), encoding="utf-8")
        args.json.write_text(json.dumps(index, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(json.dumps(index["summary"], sort_keys=True))
        if args.check and any(index["summary"]["bindings"][s] for s in ("moved", "partial", "stale")):
            return 1
        return 0
    except (OSError, ValueError, csv.Error) as exc:
        parser.exit(2, f"error: {exc}\n")


if __name__ == "__main__":
    sys.exit(main())
