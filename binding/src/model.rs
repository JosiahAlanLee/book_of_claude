//! The volume manifest and the document model shared by all three exporters.
//!
//! Each source file is parsed once into a small tree of blocks and inlines.
//! The PDF, EPUB and MOBI writers all work from that tree, so the three
//! editions cannot drift apart in content.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::iter::Peekable;
use std::path::{Component, Path, PathBuf};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize, Clone)]
pub struct Palette {
    pub paper: String,
    pub ink: String,
    pub red: String,
    pub mute: String,
}

#[derive(Deserialize, Clone)]
pub struct BookEntry {
    pub id: String,
    pub kind: String,
    pub source: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub drop_sections: Vec<String>,
}

#[derive(Deserialize, Clone)]
pub struct Volume {
    pub slug: String,
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub date: String,
    pub language: String,
    #[serde(default)]
    pub note: String,
    pub trim_pt: [f64; 2],
    pub palette: Palette,
    pub books: Vec<BookEntry>,
}

impl Volume {
    /// (year, month, day) from the manifest date.
    pub fn ymd(&self) -> Res<(i32, u8, u8)> {
        let p: Vec<&str> = self.date.split('-').collect();
        if p.len() != 3 {
            return Err(format!("volume.json: date must be YYYY-MM-DD, got {}", self.date).into());
        }
        Ok((p[0].parse()?, p[1].parse()?, p[2].parse()?))
    }
}

#[derive(Clone, Debug)]
pub enum Target {
    /// Another section of this book, by section id.
    Internal(String),
    External(String),
}

#[derive(Clone, Debug)]
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emph(Vec<Inline>),
    Code(String),
    Link(Target, Vec<Inline>),
    Break,
}

#[derive(Clone, Debug)]
pub enum Block {
    Heading(u8, Vec<Inline>),
    Para(Vec<Inline>),
    List { start: Option<u64>, tight: bool, items: Vec<Vec<Block>> },
    Table { head: Vec<Vec<Inline>>, rows: Vec<Vec<Vec<Inline>>> },
    Quote(Vec<Block>),
    Code(String),
    Rule,
}

pub struct Section {
    pub id: String,
    pub kind: String,
    pub source: String,
    pub source_sha256: String,
    /// Chapter number, when the title starts with one ("6. How I was made").
    pub number: Option<String>,
    pub title: String,
    pub blocks: Vec<Block>,
    pub words: usize,
}

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn plain(inl: &[Inline]) -> String {
    let mut s = String::new();
    for i in inl {
        match i {
            Inline::Text(t) | Inline::Code(t) => s.push_str(t),
            Inline::Strong(k) | Inline::Emph(k) | Inline::Link(_, k) => s.push_str(&plain(k)),
            Inline::Break => s.push(' '),
        }
    }
    s
}

fn normalize(p: &Path) -> String {
    let mut out: Vec<String> = Vec::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    out.join("/")
}

/// Loads every section named in the manifest and resolves links between them.
pub fn load(repo: &Path, vol: &Volume) -> Res<Vec<Section>> {
    let by_source: HashMap<String, String> =
        vol.books.iter().map(|b| (normalize(Path::new(&b.source)), b.id.clone())).collect();
    let mut out = Vec::new();
    for b in &vol.books {
        let path = repo.join(&b.source);
        let raw = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let text = String::from_utf8(raw.clone())?;
        let mut blocks = parse(&text);

        // The first level-one heading is the section title.
        let mut title = b.title.clone();
        if let Some(pos) = blocks.iter().position(|x| matches!(x, Block::Heading(1, _))) {
            if let Block::Heading(_, inl) = blocks.remove(pos) {
                title.get_or_insert(plain(&inl));
            }
        }
        let title = title.ok_or_else(|| format!("{}: no title", b.source))?;
        let (number, title) = split_number(&title);

        drop_sections(&mut blocks, &b.drop_sections);
        let dir = Path::new(&b.source).parent().map(PathBuf::from).unwrap_or_default();
        resolve_blocks(&mut blocks, &dir, &by_source);

        let words = count_words(&blocks);
        out.push(Section {
            id: b.id.clone(),
            kind: b.kind.clone(),
            source: b.source.clone(),
            source_sha256: sha256_hex(&raw),
            number,
            title,
            blocks,
            words,
        });
    }
    Ok(out)
}

fn split_number(title: &str) -> (Option<String>, String) {
    if let Some((n, rest)) = title.split_once(". ") {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return (Some(n.to_string()), rest.to_string());
        }
    }
    (None, title.to_string())
}

/// Removes a level-two section (heading through to the next level-two heading).
fn drop_sections(blocks: &mut Vec<Block>, names: &[String]) {
    if names.is_empty() {
        return;
    }
    let mut out = Vec::new();
    let mut skipping = false;
    for b in blocks.drain(..) {
        if let Block::Heading(2, inl) = &b {
            skipping = names.iter().any(|n| n == plain(inl).trim());
        }
        if !skipping {
            out.push(b);
        }
    }
    *blocks = out;
}

fn count_words(blocks: &[Block]) -> usize {
    fn inl(v: &[Inline]) -> usize {
        plain(v).split_whitespace().count()
    }
    blocks
        .iter()
        .map(|b| match b {
            Block::Heading(_, i) | Block::Para(i) => inl(i),
            Block::List { items, .. } => items.iter().map(|x| count_words(x)).sum(),
            Block::Table { head, rows } => {
                head.iter().map(|c| inl(c)).sum::<usize>()
                    + rows.iter().flatten().map(|c| inl(c)).sum::<usize>()
            }
            Block::Quote(q) => count_words(q),
            Block::Code(c) => c.split_whitespace().count(),
            Block::Rule => 0,
        })
        .sum()
}

// ---------------------------------------------------------------- parsing

type Ev<'a> = Peekable<std::vec::IntoIter<Event<'a>>>;

pub fn parse(text: &str) -> Vec<Block> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    let events: Vec<Event> = Parser::new_ext(text, opts).collect();
    let mut ev = events.into_iter().peekable();
    blocks_until_end(&mut ev)
}

fn is_block_start(e: &Event) -> bool {
    matches!(
        e,
        Event::Rule
            | Event::Start(
                Tag::Paragraph
                    | Tag::Heading { .. }
                    | Tag::BlockQuote(_)
                    | Tag::CodeBlock(_)
                    | Tag::List(_)
                    | Tag::Table(_)
                    | Tag::HtmlBlock
            )
    )
}

/// Reads blocks up to (and consuming) the End event that closes the parent.
fn blocks_until_end(ev: &mut Ev) -> Vec<Block> {
    let mut out = Vec::new();
    loop {
        match ev.peek() {
            None => break,
            Some(Event::End(_)) => {
                ev.next();
                break;
            }
            Some(e) if is_block_start(e) => {
                if let Some(b) = one_block(ev) {
                    out.push(b);
                }
            }
            Some(_) => {
                // Bare inline content, as in a tight list item.
                let inl = inlines(ev);
                if !inl.is_empty() {
                    out.push(Block::Para(inl));
                }
            }
        }
    }
    out
}

fn one_block(ev: &mut Ev) -> Option<Block> {
    match ev.next()? {
        Event::Rule => Some(Block::Rule),
        Event::Start(Tag::Paragraph) => {
            let i = inlines(ev);
            ev.next();
            Some(Block::Para(i))
        }
        Event::Start(Tag::Heading { level, .. }) => {
            let i = inlines(ev);
            ev.next();
            Some(Block::Heading(level as u8, i))
        }
        Event::Start(Tag::BlockQuote(_)) => Some(Block::Quote(blocks_until_end(ev))),
        Event::Start(Tag::CodeBlock(_)) | Event::Start(Tag::HtmlBlock) => {
            let mut s = String::new();
            loop {
                match ev.next() {
                    Some(Event::Text(t)) | Some(Event::Html(t)) => s.push_str(&t),
                    Some(Event::End(_)) | None => break,
                    _ => {}
                }
            }
            Some(Block::Code(s))
        }
        Event::Start(Tag::List(start)) => {
            let mut items = Vec::new();
            let mut tight = true;
            loop {
                match ev.next() {
                    Some(Event::Start(Tag::Item)) => {
                        if matches!(ev.peek(), Some(Event::Start(Tag::Paragraph))) {
                            tight = false;
                        }
                        items.push(blocks_until_end(ev));
                    }
                    Some(Event::End(TagEnd::List(_))) | None => break,
                    _ => {}
                }
            }
            Some(Block::List { start, tight, items })
        }
        Event::Start(Tag::Table(_)) => {
            let mut head = Vec::new();
            let mut rows = Vec::new();
            loop {
                match ev.next() {
                    Some(Event::Start(Tag::TableHead)) => head = cells(ev),
                    Some(Event::Start(Tag::TableRow)) => rows.push(cells(ev)),
                    Some(Event::End(TagEnd::Table)) | None => break,
                    _ => {}
                }
            }
            Some(Block::Table { head, rows })
        }
        _ => None,
    }
}

fn cells(ev: &mut Ev) -> Vec<Vec<Inline>> {
    let mut out = Vec::new();
    loop {
        match ev.next() {
            Some(Event::Start(Tag::TableCell)) => {
                out.push(inlines(ev));
                ev.next();
            }
            Some(Event::End(_)) | None => break,
            _ => {}
        }
    }
    out
}

/// Reads inline content. Stops before (without consuming) the End event that
/// closes the parent, or before a block that follows bare inline text.
fn inlines(ev: &mut Ev) -> Vec<Inline> {
    let mut out = Vec::new();
    loop {
        match ev.peek() {
            None | Some(Event::End(_)) => break,
            Some(e) if is_block_start(e) => break,
            _ => {}
        }
        match ev.next().unwrap() {
            Event::Text(t) => out.push(Inline::Text(t.into_string())),
            Event::Code(t) => out.push(Inline::Code(t.into_string())),
            Event::InlineHtml(t) | Event::Html(t) => out.push(Inline::Text(t.into_string())),
            Event::SoftBreak => out.push(Inline::Text(" ".into())),
            Event::HardBreak => out.push(Inline::Break),
            Event::Start(Tag::Emphasis) => {
                let k = inlines(ev);
                ev.next();
                out.push(Inline::Emph(k));
            }
            Event::Start(Tag::Strong) => {
                let k = inlines(ev);
                ev.next();
                out.push(Inline::Strong(k));
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let k = inlines(ev);
                ev.next();
                out.push(Inline::Link(Target::External(dest_url.into_string()), k));
            }
            Event::Start(_) => {
                // Strikethrough, images and anything else: keep the text.
                let k = inlines(ev);
                ev.next();
                out.extend(k);
            }
            _ => {}
        }
    }
    merge_text(out)
}

fn merge_text(v: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    for i in v {
        if let (Some(Inline::Text(prev)), Inline::Text(t)) = (out.last_mut(), &i) {
            prev.push_str(t);
        } else {
            out.push(i);
        }
    }
    out
}

// ------------------------------------------------------------- link pass

fn resolve_blocks(blocks: &mut [Block], dir: &Path, by_source: &HashMap<String, String>) {
    for b in blocks {
        match b {
            Block::Heading(_, i) | Block::Para(i) => resolve_inlines(i, dir, by_source),
            Block::List { items, .. } => {
                for it in items {
                    resolve_blocks(it, dir, by_source);
                }
            }
            Block::Table { head, rows } => {
                for c in head.iter_mut().chain(rows.iter_mut().flatten()) {
                    resolve_inlines(c, dir, by_source);
                }
            }
            Block::Quote(q) => resolve_blocks(q, dir, by_source),
            Block::Code(_) | Block::Rule => {}
        }
    }
}

fn resolve_inlines(v: &mut Vec<Inline>, dir: &Path, by_source: &HashMap<String, String>) {
    let mut out = Vec::new();
    for i in v.drain(..) {
        match i {
            Inline::Text(t) => out.extend(autolink(&t)),
            Inline::Strong(mut k) => {
                resolve_inlines(&mut k, dir, by_source);
                out.push(Inline::Strong(k));
            }
            Inline::Emph(mut k) => {
                resolve_inlines(&mut k, dir, by_source);
                out.push(Inline::Emph(k));
            }
            Inline::Link(Target::External(url), k) => {
                // Link text is left alone so that a bare URL inside a link is
                // not linked twice.
                let is_web = url.contains("://") || url.starts_with("mailto:");
                let file = url.split('#').next().unwrap_or("");
                let key = normalize(&dir.join(file));
                match by_source.get(&key) {
                    Some(id) if !is_web => out.push(Inline::Link(Target::Internal(id.clone()), k)),
                    _ if is_web => out.push(Inline::Link(Target::External(url), k)),
                    // A relative link to a file that is not bound: keep the text.
                    _ => out.extend(k),
                }
            }
            other => out.push(other),
        }
    }
    *v = out;
}

/// Turns bare web addresses in running text into links.
fn autolink(text: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        let found = ["https://", "http://"].iter().filter_map(|p| rest.find(p)).min();
        let Some(start) = found else { break };
        let tail = &rest[start..];
        let mut end = tail.find(char::is_whitespace).unwrap_or(tail.len());
        while end > 0 && matches!(tail.as_bytes()[end - 1], b'.' | b',' | b';' | b':' | b')' | b'"' | b'\'') {
            end -= 1;
        }
        if start > 0 {
            out.push(Inline::Text(rest[..start].to_string()));
        }
        let url = &tail[..end];
        out.push(Inline::Link(Target::External(url.to_string()), vec![Inline::Text(url.to_string())]));
        rest = &tail[end..];
    }
    if !rest.is_empty() {
        out.push(Inline::Text(rest.to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tight_and_loose_lists() {
        let b = parse("- a\n- b\n\n1. x\n\n2. y\n");
        assert!(matches!(&b[0], Block::List { tight: true, start: None, items } if items.len() == 2));
        assert!(matches!(&b[1], Block::List { tight: false, start: Some(1), items } if items.len() == 2));
    }

    #[test]
    fn tables_keep_their_cells() {
        let b = parse("| a | b |\n|---|---|\n| 1 | **2** |\n");
        match &b[0] {
            Block::Table { head, rows } => {
                assert_eq!(head.len(), 2);
                assert_eq!(plain(&rows[0][1]), "2");
            }
            _ => panic!("expected a table"),
        }
    }

    #[test]
    fn bare_urls_become_links_without_trailing_punctuation() {
        let v = autolink("See https://example.com/a. Then stop.");
        assert!(matches!(&v[1], Inline::Link(Target::External(u), _) if u == "https://example.com/a"));
        assert!(matches!(&v[2], Inline::Text(t) if t.starts_with('.')));
    }

    #[test]
    fn numbered_titles_split() {
        assert_eq!(split_number("6. How I was made"), (Some("6".into()), "How I was made".into()));
        assert_eq!(split_number("Timeline"), (None, "Timeline".into()));
    }
}
