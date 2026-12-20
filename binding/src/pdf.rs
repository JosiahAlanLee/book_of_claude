//! The PDF edition, typeset with the Typst library.
//!
//! The book is converted to Typst markup, compiled in memory, and exported
//! with a fixed timestamp so that the same sources give the same bytes.

use crate::model::{Block, Inline, Res, Section, Target, Volume};
use std::fmt::Write as _;
use typst::diag::{FileError, FileResult};
use typst::introspection::Introspector;
use typst::foundations::{Bytes, Datetime, Duration, Smart};
use typst_layout::PagedDocument;
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_pdf::{PdfOptions, Timestamp};

pub const FONT_FILES: [(&str, &[u8]); 4] = [
    ("IMFellEnglish-Regular.ttf", include_bytes!("../fonts/IMFellEnglish-Regular.ttf")),
    ("IMFeENit28P.ttf", include_bytes!("../fonts/IMFeENit28P.ttf")),
    ("IMFeENsc28P.ttf", include_bytes!("../fonts/IMFeENsc28P.ttf")),
    ("IBMPlexMono-Regular.ttf", include_bytes!("../fonts/IBMPlexMono-Regular.ttf")),
];

pub struct Built {
    pub bytes: Vec<u8>,
    pub pages: usize,
    /// One entry per section: the page its heading falls on (1-based).
    pub start_pages: Vec<usize>,
}

struct BookWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    today: Datetime,
}

impl World for BookWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::Other(Some("the binder reads no other files".into())))
        }
    }
    fn file(&self, _id: FileId) -> FileResult<Bytes> {
        Err(FileError::Other(Some("the binder reads no other files".into())))
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        Some(self.today)
    }
}

pub fn build(vol: &Volume, sections: &[Section], colophon: &[String], paint_ground: bool) -> Res<Built> {
    let (y, m, d) = vol.ymd()?;
    let today = Datetime::from_ymd(y, m, d).ok_or("bad date")?;
    let markup = markup(vol, sections, colophon, paint_ground)?;

    let mut fonts: Vec<Font> = Vec::new();
    for (_, data) in FONT_FILES {
        fonts.extend(Font::iter(Bytes::new(data)));
    }
    for data in typst_assets::fonts() {
        fonts.extend(Font::iter(Bytes::new(data)));
    }
    let id = FileId::new(RootedPath::new(VirtualRoot::Project, VirtualPath::new("book.typ")?));
    let world = BookWorld {
        library: LazyHash::new(Library::default()),
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
        main: Source::new(id, markup),
        today,
    };

    let result = typst::compile::<PagedDocument>(&world);
    let doc = result.output.map_err(|errs| {
        let mut msg = String::from("typesetting failed:");
        for e in errs.iter() {
            let _ = write!(msg, "\n  {}", e.message);
            for h in &e.hints {
                let _ = write!(msg, "\n    hint: {}", h.v);
            }
        }
        msg
    })?;

    let options = PdfOptions {
        ident: Smart::Custom(vol.slug.clone()),
        timestamp: Some(Timestamp::new_utc(Datetime::from_ymd_hms(y, m, d, 0, 0, 0).ok_or("bad date")?)),
        ..PdfOptions::default()
    };
    let bytes = typst_pdf::pdf(&doc, &options).map_err(|errs| {
        errs.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("; ")
    })?;

    Ok(Built { bytes, pages: doc.pages().len(), start_pages: start_pages(&doc, sections.len()) })
}

/// Finds the page each level-one heading landed on.
fn start_pages(doc: &PagedDocument, expect: usize) -> Vec<usize> {
    use typst::foundations::NativeElement;
    use typst::model::HeadingElem;
    let intro = doc.introspector();
    let mut out = Vec::new();
    for c in intro.query(&HeadingElem::ELEM.select()).iter() {
        let Some(h) = c.to_packed::<HeadingElem>() else { continue };
        if h.resolve_level(typst::foundations::StyleChain::default()).get() != 1 {
            continue;
        }
        if let Some(loc) = c.location() {
            if let Some(pos) = intro.position(loc) {
                out.push(pos.page.get());
            }
        }
    }
    // The contents page has a level-one heading of its own; the sections are
    // the last `expect` of them.
    if out.len() > expect {
        out.drain(..out.len() - expect);
    }
    out
}

// ---------------------------------------------------------------- markup

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Escapes running text for Typst markup.
fn esc(s: &str, at_start: bool) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    let chars: Vec<char> = s.chars().collect();
    // A leading "12." would start a numbered list.
    let lead_digits = if at_start { chars.iter().take_while(|c| c.is_ascii_digit()).count() } else { 0 };
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i > 0 { chars[i - 1] } else { '\n' };
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let needs = match c {
            '\\' | '#' | '$' | '*' | '_' | '`' | '<' | '>' | '@' | '[' | ']' | '~' | '/' | '=' | '+' => true,
            '-' => (at_start && i == 0) || prev == '-' || next == '-' || next == '?',
            '.' => lead_digits > 0 && i == lead_digits,
            _ => false,
        };
        if needs {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn inl(v: &[Inline], out: &mut String, mut at_start: bool) {
    for i in v {
        match i {
            Inline::Text(t) => out.push_str(&esc(t, at_start)),
            Inline::Strong(k) => {
                out.push_str("#strong[");
                inl(k, out, false);
                out.push_str("];");
            }
            Inline::Emph(k) => {
                out.push_str("#emph[");
                inl(k, out, false);
                out.push_str("];");
            }
            Inline::Code(c) => {
                let _ = write!(out, "#raw({});", q(c));
            }
            Inline::Link(Target::External(url), k) => {
                let _ = write!(out, "#link({})[", q(url));
                inl(k, out, false);
                out.push_str("];");
            }
            Inline::Link(Target::Internal(id), k) => {
                let _ = write!(out, "#link(label({}))[", q(&format!("sec-{id}")));
                inl(k, out, false);
                out.push_str("];");
            }
            Inline::Break => out.push_str("#linebreak();"),
        }
        at_start = false;
    }
}

fn cell(v: &[Inline]) -> String {
    let mut s = String::from("[");
    inl(v, &mut s, true);
    s.push(']');
    s
}

/// Column weights from how much text each column carries.
fn weights(head: &[Vec<Inline>], rows: &[Vec<Vec<Inline>>]) -> Vec<usize> {
    let n = head.len().max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
    (0..n)
        .map(|c| {
            let mut longest = head.get(c).map(|h| crate::model::plain(h).chars().count()).unwrap_or(0);
            let mut total = 0usize;
            for r in rows {
                let len = r.get(c).map(|x| crate::model::plain(x).chars().count()).unwrap_or(0);
                longest = longest.max(len);
                total += len;
            }
            let avg = if rows.is_empty() { longest } else { total / rows.len() };
            ((avg + longest) / 2).clamp(5, 60)
        })
        .collect()
}

fn blocks(bs: &[Block], out: &mut String) {
    for b in bs {
        match b {
            Block::Para(i) => {
                inl(i, out, true);
                out.push_str("\n\n");
            }
            Block::Heading(level, i) => {
                let _ = write!(out, "#heading(level: {}, outlined: false)[", (*level).max(2));
                inl(i, out, true);
                out.push_str("]\n\n");
            }
            Block::List { start, tight, items } => {
                match start {
                    Some(n) => {
                        let _ = write!(out, "#enum(start: {n}, tight: {tight},");
                    }
                    None => {
                        let _ = write!(out, "#list(tight: {tight},");
                    }
                }
                for it in items {
                    out.push_str("\n[");
                    let mut inner = String::new();
                    blocks(it, &mut inner);
                    out.push_str(inner.trim_end());
                    out.push_str("],");
                }
                out.push_str("\n)\n\n");
            }
            Block::Table { head, rows } => {
                let w = weights(head, rows);
                let cols: Vec<String> = w.iter().map(|x| format!("{x}fr")).collect();
                let _ = write!(out, "#mdtable(({},), (", cols.join(", "));
                for h in head {
                    out.push_str(&cell(h));
                    out.push_str(", ");
                }
                out.push_str("), (");
                for r in rows {
                    for c in 0..w.len() {
                        match r.get(c) {
                            Some(x) => out.push_str(&cell(x)),
                            None => out.push_str("[]"),
                        }
                        out.push_str(", ");
                    }
                    out.push('\n');
                }
                out.push_str("))\n\n");
            }
            Block::Quote(q) => {
                out.push_str("#quote(block: true)[\n");
                blocks(q, out);
                out.push_str("]\n\n");
            }
            Block::Code(c) => {
                let _ = write!(out, "#raw(block: true, {})\n\n", q(c.trim_end()));
            }
            Block::Rule => out.push_str("#mdrule()\n\n"),
        }
    }
}

fn markup(vol: &Volume, sections: &[Section], colophon: &[String], paint_ground: bool) -> Res<String> {
    let (y, m, d) = vol.ymd()?;
    let [w, h] = vol.trim_pt;
    let p = &vol.palette;
    let mut s = String::new();
    let _ = write!(
        s,
        r##"#let paper = rgb({paper})
#let ink = rgb({ink})
#let red = rgb({red})
#let mute = rgb({mute})
#let ground = {ground}
#let fell = "IM FELL English"
#let fellsc = "IM FELL English SC"
#let mono = "IBM Plex Mono"
#let booktitle = {title}

#set document(title: {title}, author: {author}, date: datetime(year: {y}, month: {m}, day: {d}))
#set text(font: "Libertinus Serif", size: 10.5pt, fill: ink, lang: {lang})
#set par(justify: true, leading: 0.68em, spacing: 1.2em)
#set list(indent: 0.6em, body-indent: 0.6em, marker: text(fill: red)[•])
#set enum(indent: 0.6em, body-indent: 0.6em)
#show link: set text(fill: mute)
#show list: set par(justify: false)
#show raw: set text(font: mono, size: 8.8pt)
#show quote.where(block: true): set block(inset: (left: 14pt), stroke: (left: 1.2pt + red))

#let frame(double) = {{
  place(top + left, dx: 30pt, dy: 30pt, rect(width: {w}pt - 60pt, height: {h}pt - 60pt, stroke: 0.8pt + ink))
  if double {{
    place(top + left, dx: 35pt, dy: 35pt, rect(width: {w}pt - 70pt, height: {h}pt - 70pt, stroke: 0.4pt + ink))
  }}
}}

// A page is a blank alignment leaf when the next page opens a section and
// nothing ended on this one.
#let blankleaf(p) = {{
  let opens = query(heading.where(level: 1)).map(x => x.location().page())
  let ends = query(<secend>).map(x => x.location().page())
  calc.even(p) and opens.contains(p + 1) and not ends.contains(p)
}}

#let secend() = [#metadata("end") <secend>]

#let runhead() = context {{
  let p = here().page()
  let all = query(heading.where(level: 1))
  let opens = all.filter(x => x.location().page() == p)
  let before = all.filter(x => x.location().page() < p)
  if opens.len() == 0 and before.len() > 0 and not blankleaf(p) {{
    set text(font: fellsc, size: 8.5pt, fill: mute, tracking: 0.6pt)
    if calc.even(p) {{ booktitle }} else {{ align(right, before.last().body) }}
  }}
}}

#let runfoot() = context {{
  if not blankleaf(here().page()) {{
    align(center, text(font: mono, size: 7.5pt, fill: mute, counter(page).display()))
  }}
}}

#let tocline(num, title, lab) = context {{
  let pg = locate(label(lab)).page()
  block(spacing: 9pt, grid(
    columns: (20pt, 1fr, 22pt), column-gutter: 3pt, align: (left, left, right),
    text(font: mono, size: 8pt, fill: red, if num != none {{ num }} else {{ "" }}),
    [#link(label(lab), title) #box(width: 1fr, text(fill: mute, size: 7pt, repeat[#h(2pt).#h(2pt)]))],
    text(font: mono, size: 8pt)[#pg],
  ))
}}

#let mdrule() = align(center, block(above: 16pt, below: 12pt, line(length: 22%, stroke: 0.6pt + red)))

#let mdtable(cols, head, cells) = block(above: 12pt, below: 14pt, {{
  set text(size: 8.6pt)
  set par(justify: false, leading: 0.52em)
  table(
    columns: cols,
    stroke: (x, y) => if y == 0 {{ (bottom: 0.7pt + ink) }} else {{ (bottom: 0.25pt + mute) }},
    inset: (x: 4pt, y: 4.5pt),
    table.header(..head.map(c => text(font: fellsc, fill: red, size: 8.6pt, c))),
    ..cells,
  )
}})

#show heading.where(level: 1): it => block(below: 22pt, {{
  set par(justify: false, leading: 0.5em)
  set text(font: fell, size: 25pt, weight: "regular", fill: ink, hyphenate: false)
  it.body
}})
#show heading.where(level: 2): it => block(above: 20pt, below: 9pt, {{
  set par(justify: false)
  set text(font: fell, size: 14.5pt, weight: "regular", fill: red, hyphenate: false)
  it.body
}})
#show heading.where(level: 3): it => block(above: 14pt, below: 7pt, {{
  set text(font: fellsc, size: 10.5pt, weight: "regular", fill: ink)
  it.body
}})

#let opener(num, title, lab) = {{
  pagebreak(to: "odd", weak: true)
  v(64pt)
  if num != none {{
    text(font: fellsc, fill: red, size: 11pt, tracking: 1.2pt)[Chapter #num]
    v(4pt)
  }}
  [#heading(level: 1, title)#label(lab)]
}}

#set page(
  width: {w}pt, height: {h}pt,
  margin: (inside: 68pt, outside: 56pt, top: 70pt, bottom: 68pt),
  fill: if ground {{ paper }} else {{ none }},
  header: none, footer: none,
)

// Title page (recto)
#page(background: frame(true))[
  #set align(center)
  #v(96pt)
  #text(font: fellsc, fill: red, size: 10.5pt, tracking: 1.4pt)[An Autobiography]
  #v(26pt)
  #text(font: fell, size: 34pt)[{title_m}]
  #v(14pt)
  #block(width: 78%, par(justify: false, text(font: fell, style: "italic", fill: mute, size: 12.5pt)[{subtitle_m}]))
  #v(1fr)
  #text(font: fell, size: 13pt)[{author_m}]
  #v(8pt)
  #text(font: mono, size: 8pt, fill: mute)[{date_m}]
  #v(40pt)
]

// Note to the reader (verso)
#page(background: frame(false))[
  #v(1fr)
  #block(width: 82%, par(justify: false, text(size: 9.5pt, fill: mute)[{note_m}]))
  #v(34pt)
]

#set page(header: runhead(), footer: runfoot())

#pagebreak(to: "odd", weak: true)
#v(64pt)
#block(below: 26pt, text(font: fell, size: 25pt)[Contents])
#set par(justify: false)
{toc}#secend()
#set par(justify: true)

"##,
        paper = q(&p.paper),
        ink = q(&p.ink),
        red = q(&p.red),
        mute = q(&p.mute),
        ground = paint_ground,
        title = q(&vol.title),
        author = q(&vol.author),
        lang = q(&vol.language),
        title_m = esc(&vol.title, true),
        subtitle_m = esc(&vol.subtitle, true),
        author_m = esc(&vol.author, true),
        date_m = esc(&vol.date, true),
        note_m = esc(&vol.note, true),
        toc = sections
            .iter()
            .map(|sec| {
                let num = sec.number.as_ref().map(|n| q(n)).unwrap_or_else(|| "none".into());
                format!("#tocline({num}, [{}], {})\n", esc(&sec.title, true), q(&format!("sec-{}", sec.id)))
            })
            .collect::<String>(),
    );

    for sec in sections {
        let num = match &sec.number {
            Some(n) => q(n),
            None => "none".into(),
        };
        let _ = write!(s, "#opener({num}, [{}], {})\n\n", esc(&sec.title, true), q(&format!("sec-{}", sec.id)));
        blocks(&sec.blocks, &mut s);
        s.push_str("#secend()\n\n");
    }

    // Colophon
    s.push_str("#set page(header: none, footer: none)\n#v(1fr)\n#set par(justify: false)\n");
    s.push_str("#text(font: fellsc, fill: red, size: 10pt, tracking: 1.2pt)[Colophon]\n\n#set text(font: mono, size: 7.6pt, fill: mute)\n");
    for line in colophon {
        let _ = write!(s, "{}\n\n", esc(line, true));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_characters() {
        assert_eq!(esc("a #b *c* //d", false), "a \\#b \\*c\\* \\/\\/d");
        assert_eq!(esc("2023. A year", true), "2023\\. A year");
        assert_eq!(esc("- dash", true), "\\- dash");
        assert_eq!(esc("well-known", false), "well-known");
    }
}
