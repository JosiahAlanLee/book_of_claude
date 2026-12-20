# Build, editions and validation gates

The binder follows the layout of the Codex series: a `volume.json` manifest at the root, a
`binding/` directory holding the binder, outputs in `binding/out/`, and a `binding-log.json`
written beside them. The difference is the language. The Codex volumes are bound by Python
scripts; this one is bound by a single Rust program with no Python, LaTeX or Calibre needed.

## Running it

```
cargo run --release --manifest-path binding/Cargo.toml              # all three editions
cargo run --release --manifest-path binding/Cargo.toml -- --check   # build twice, compare bytes
cargo run --release --manifest-path binding/Cargo.toml -- --format pdf --no-ground
cargo test --release --manifest-path binding/Cargo.toml
```

| Flag | Meaning |
| --- | --- |
| `--format all\|pdf\|epub\|mobi` | Which editions to write. Comma-separated or repeated. Default `all`. |
| `--no-ground` | Leave the PDF page white instead of painting the paper colour. Use this for printing. |
| `--check` | Build everything twice and fail unless the two builds are byte-identical. |
| `--repo DIR` | Repository root. Default: the nearest parent directory holding `volume.json`. |
| `--out DIR` | Output directory. Default `binding/out`. |

The first build compiles the typesetting engine and takes several minutes. Later builds take seconds.

## The manifest

`volume.json` names the title, author, date, trim size, palette and the ordered list of sources.
Each entry in `books` has an `id`, a `kind` (`front`, `chapter` or `back`) and a `source` path.
The first level-one heading in a source becomes the section title, unless the entry gives a `title`.
A title that begins with a number and a full stop ("6. How I was made") is treated as a numbered chapter.
`drop_sections` removes named level-two sections from the bound editions; it is used to leave the
repository's own table of contents and build notes out of the book.

To add a chapter, write the markdown file and add one entry to `books`.

## Editions

| Output | Local path |
| --- | --- |
| PDF | `binding/out/Book_of_Claude.pdf` |
| EPUB 3 | `binding/out/Book_of_Claude.epub` |
| MOBI | `binding/out/Book_of_Claude.mobi` |
| Binding log | `binding/out/binding-log.json` |

1. **PDF.** Typeset with the Typst library. `504 x 720 pt` (`7 x 10 in`) leaves, the Codex palette
   (`#ede6d4` ground, `#161918` ink, `#a32b24` rubrication), IM Fell English for display and
   Libertinus Serif for text. Title recto, note verso, contents, then every section opening on a
   recto, with clean blank leaves where alignment needs one. Running heads, folios, linked contents,
   and a colophon listing the hash of every source bound.
2. **EPUB.** EPUB 3 with an NCX for older readers, written directly as a zip container. Links
   between sections are kept. It passes EPUBCheck with no messages.
3. **MOBI.** Mobipocket 6, the format older Kindles read from USB. The writer is in
   `binding/src/mobi.rs` and its header layout is documented there. The text is plain ASCII with
   numeric entities, so no character is split across records. It has a linked contents page and no
   cover image. Amazon's Send to Kindle service stopped accepting MOBI some years ago; for a
   current Kindle, send the EPUB.

All three editions are made from one parsed copy of the sources, so they cannot differ in content.

## Reproducibility

Every timestamp in every file comes from the `date` field in `volume.json`. Nothing reads the
clock. The same sources and the same binder give the same bytes, and `--check` proves it on each
run. The commit hash is recorded in the log but is deliberately kept out of the bound files, so
that committing does not change them.

## Validation gates

Each file is re-read from its written bytes before the build is reported as good.

- **PDF**: the page count matches what was typeset; every leaf is exactly the trim size; every
  section opens on a recto (`start_page % 2 == 1`); sections are in manifest order.
- **EPUB**: the `mimetype` entry is first and uncompressed; every manifest item exists; every
  XHTML and NCX file is well-formed XML; every internal link resolves; the contents list every section.
- **MOBI**: the record table is contiguous; the PalmDOC, MOBI and EXTH headers agree with each
  other and with the records; the text rebuilt from its records has the declared length and is
  ASCII; every `filepos` link lands on the heading it is meant to reach.

`binding-log.json` records the SHA-256 of the manifest, of every source and of every output, the
word count and PDF start page of every section, and the checks that passed.

## What the binder does not do

- There is no illustrated edition and no vellum finishing. This book has no plates.
- There is no cover image in any edition.
- MOBI is the old format, not KF8/AZW3.
- Images in the markdown are not carried over. The book has none.
