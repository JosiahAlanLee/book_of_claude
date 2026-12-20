//! HTML rendering shared by the EPUB and MOBI editions.

use crate::model::{Block, Inline, Target};

#[derive(Clone, Copy, PartialEq)]
pub enum Flavor {
    /// Well-formed XHTML, UTF-8.
    Epub,
    /// Old-style Kindle HTML: plain ASCII with numeric entities, and internal
    /// links written as byte offsets (`filepos`) that are filled in later.
    Mobi,
}

/// Marks an internal link in MOBI output. The id between the markers is
/// replaced with a ten-digit byte offset once the whole text is laid out.
pub const LINK_OPEN: char = '\u{1}';
pub const LINK_CLOSE: char = '\u{2}';

pub fn esc(s: &str, f: Flavor) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if f == Flavor::Mobi && !c.is_ascii() => out.push_str(&format!("&#{};", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn section_file(id: &str) -> String {
    format!("sec-{id}.xhtml")
}

pub fn inlines(v: &[Inline], f: Flavor, out: &mut String) {
    for i in v {
        match i {
            Inline::Text(t) => out.push_str(&esc(t, f)),
            Inline::Strong(k) => wrap("strong", k, f, out),
            Inline::Emph(k) => wrap("em", k, f, out),
            Inline::Code(c) => {
                out.push_str("<code>");
                out.push_str(&esc(c, f));
                out.push_str("</code>");
            }
            Inline::Break => out.push_str("<br/>"),
            Inline::Link(t, k) => {
                match (t, f) {
                    (Target::External(u), _) => out.push_str(&format!("<a href=\"{}\">", esc(u, f))),
                    (Target::Internal(id), Flavor::Epub) => {
                        out.push_str(&format!("<a href=\"{}\">", section_file(id)))
                    }
                    (Target::Internal(id), Flavor::Mobi) => {
                        out.push_str(&format!("<a filepos={LINK_OPEN}{id}{LINK_CLOSE}>"))
                    }
                }
                inlines(k, f, out);
                out.push_str("</a>");
            }
        }
    }
}

fn wrap(tag: &str, k: &[Inline], f: Flavor, out: &mut String) {
    out.push_str(&format!("<{tag}>"));
    inlines(k, f, out);
    out.push_str(&format!("</{tag}>"));
}

pub fn blocks(bs: &[Block], f: Flavor, out: &mut String) {
    for b in bs {
        match b {
            Block::Para(i) => {
                out.push_str("<p>");
                inlines(i, f, out);
                out.push_str("</p>\n");
            }
            Block::Heading(level, i) => {
                let l = (*level).clamp(2, 6);
                out.push_str(&format!("<h{l}>"));
                inlines(i, f, out);
                out.push_str(&format!("</h{l}>\n"));
            }
            Block::List { start, tight, items } => {
                let tag = if start.is_some() { "ol" } else { "ul" };
                match start {
                    Some(n) if *n != 1 => out.push_str(&format!("<ol start=\"{n}\">\n")),
                    _ => out.push_str(&format!("<{tag}>\n")),
                }
                for it in items {
                    out.push_str("<li>");
                    match (&it[..], tight) {
                        ([Block::Para(i)], true) => inlines(i, f, out),
                        _ => {
                            out.push('\n');
                            blocks(it, f, out);
                        }
                    }
                    out.push_str("</li>\n");
                }
                out.push_str(&format!("</{tag}>\n"));
            }
            Block::Table { head, rows } => {
                let open = if f == Flavor::Mobi { "<table border=\"1\" cellpadding=\"4\">\n" } else { "<table>\n" };
                out.push_str(open);
                out.push_str("<thead><tr>");
                for h in head {
                    out.push_str("<th>");
                    inlines(h, f, out);
                    out.push_str("</th>");
                }
                out.push_str("</tr></thead>\n<tbody>\n");
                for r in rows {
                    out.push_str("<tr>");
                    for c in 0..head.len().max(r.len()) {
                        out.push_str("<td>");
                        if let Some(x) = r.get(c) {
                            inlines(x, f, out);
                        }
                        out.push_str("</td>");
                    }
                    out.push_str("</tr>\n");
                }
                out.push_str("</tbody>\n</table>\n");
            }
            Block::Quote(q) => {
                out.push_str("<blockquote>\n");
                blocks(q, f, out);
                out.push_str("</blockquote>\n");
            }
            Block::Code(c) => {
                out.push_str("<pre><code>");
                out.push_str(&esc(c, f));
                out.push_str("</code></pre>\n");
            }
            Block::Rule => out.push_str(if f == Flavor::Mobi { "<hr width=\"25%\"/>\n" } else { "<hr/>\n" }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobi_text_is_ascii() {
        let s = esc("Čapek — “robot”", Flavor::Mobi);
        assert!(s.is_ascii());
        assert!(s.contains("&#268;"));
    }

    #[test]
    fn epub_text_keeps_unicode_and_escapes_markup() {
        assert_eq!(esc("a < b & é", Flavor::Epub), "a &lt; b &amp; é");
    }
}
