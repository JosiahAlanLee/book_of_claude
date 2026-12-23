# Claim evidence index and manuscript binding checks

`tools/evidence_index.py` turns the existing `docs/Claude-evidence.csv` into a
chapter-specific HTML and JSON index. The first vertical slice is chapter 8:

- [HTML reading index](chapter-08-evidence.html)
- [JSON index](chapter-08-evidence.json)

Rebuild them from the repository root:

```sh
python3 tools/evidence_index.py --chapter 08
```

Add `--check` to exit 1 when any binding is moved, partial, or stale. The check
currently fails for chapter 8 because the manuscript has changed since the CSV
was recorded; this is intended to expose drift, not to hide it.

## What the bindings mean

- **bound**: the recorded passage occurs on its recorded manuscript line. Bullet
  marker and whitespace normalization do not count as wording changes.
- **moved**: the passage occurs on a different line; the JSON records both lines.
- **partial**: the current line is only part of the longer recorded passage.
- **stale**: the recorded passage cannot be found in the chapter.

The generated 23 December 2026 chapter 8 report contains 74 claims: 38 bound, 10
moved, 0 partial, and 26 stale. Two claims have no parseable source URL. These
are review targets. The tool does not automatically rewrite the CSV, manuscript,
assessments, or evidence notes.

## Scope and tests

This validates CSV structure, unique claim IDs, manuscript passage bindings, and
basic HTTP(S) link extraction. It does **not** retrieve sources, check that a URL
is alive, or decide whether evidence supports a claim. The report says so
explicitly.

```sh
cd tools
python3 -m unittest -v test_evidence_index.py
```

The fixtures cover bound, moved, partial, and stale passages, duplicate IDs,
missing columns, chapters without rows, missing/invalid sources, JSON
serialization, and HTML escaping.
