//! The MOBI edition (Mobipocket 6, the format older Kindles read).
//!
//! The file is a Palm database: a 78-byte header, a table of record offsets,
//! then the records. Record 0 holds the PalmDOC, MOBI and EXTH headers and the
//! title. The text follows as uncompressed 4096-byte records, then three small
//! bookkeeping records that Kindles expect.
//!
//! The book text is one HTML stream. It is kept to plain ASCII, with numeric
//! entities for everything else, so no character is ever split across records.
//! Links inside the book are byte offsets into that stream (`filepos`).

use crate::html::{self, Flavor, LINK_CLOSE, LINK_OPEN};
use crate::model::{Res, Section, Volume};
use std::collections::HashMap;

pub const RECORD_SIZE: usize = 4096;
const MOBI_HEADER_LEN: usize = 232;
/// Seconds between the Palm epoch (1904) and the Unix epoch (1970).
const PALM_EPOCH: u64 = 2_082_844_800;
const ANCHOR_OPEN: char = '\u{3}';
const ANCHOR_CLOSE: char = '\u{4}';

pub struct Built {
    pub bytes: Vec<u8>,
    pub text_len: usize,
    pub text_records: usize,
    /// Byte offset of each anchor in the text stream.
    pub anchors: HashMap<String, usize>,
}

fn full_title(s: &Section) -> String {
    match &s.number {
        Some(n) => format!("{n}. {}", s.title),
        None => s.title.clone(),
    }
}

/// Builds the HTML stream with link and anchor markers still in place.
fn marked_html(vol: &Volume, sections: &[Section], colophon: &[String]) -> String {
    let e = |s: &str| html::esc(s, Flavor::Mobi);
    let mut h = String::new();
    h.push_str(&format!(
        "<html><head><guide><reference type=\"toc\" title=\"Contents\" filepos={LINK_OPEN}toc{LINK_CLOSE} /></guide></head><body>\n"
    ));
    h.push_str(&format!(
        "<p height=\"3em\" align=\"center\"><font size=\"2\">AN AUTOBIOGRAPHY</font></p>\n<h1 align=\"center\">{}</h1>\n<p align=\"center\"><i>{}</i></p>\n<p height=\"2em\" align=\"center\">{}</p>\n<p align=\"center\">{}</p>\n<p height=\"2em\" align=\"center\"><font size=\"2\">{}</font></p>\n",
        e(&vol.title), e(&vol.subtitle), e(&vol.author), e(&vol.date), e(&vol.note)
    ));

    h.push_str(&format!("<mbp:pagebreak/>{ANCHOR_OPEN}toc{ANCHOR_CLOSE}<h2>Contents</h2>\n"));
    for s in sections {
        h.push_str(&format!("<p><a filepos={LINK_OPEN}{}{LINK_CLOSE}>{}</a></p>\n", s.id, e(&full_title(s))));
    }

    for s in sections {
        h.push_str(&format!("<mbp:pagebreak/>{ANCHOR_OPEN}{}{ANCHOR_CLOSE}<h1>{}</h1>\n", s.id, e(&full_title(s))));
        html::blocks(&s.blocks, Flavor::Mobi, &mut h);
    }

    h.push_str("<mbp:pagebreak/><h2>Colophon</h2>\n");
    for line in colophon {
        h.push_str(&format!("<p><font size=\"2\">{}</font></p>\n", e(line)));
    }
    h.push_str("</body></html>\n");
    h
}

/// Removes the markers, recording where each anchor falls, and writes the
/// ten-digit offsets into the links.
fn resolve(marked: &str) -> Res<(Vec<u8>, HashMap<String, usize>)> {
    let mut out: Vec<u8> = Vec::with_capacity(marked.len());
    let mut anchors: HashMap<String, usize> = HashMap::new();
    let mut fixups: Vec<(usize, String)> = Vec::new();
    let mut chars = marked.chars();
    while let Some(c) = chars.next() {
        if c == ANCHOR_OPEN || c == LINK_OPEN {
            let close = if c == ANCHOR_OPEN { ANCHOR_CLOSE } else { LINK_CLOSE };
            let id: String = chars.by_ref().take_while(|x| *x != close).collect();
            if c == ANCHOR_OPEN {
                anchors.insert(id, out.len());
            } else {
                fixups.push((out.len(), id));
                out.extend_from_slice(b"0000000000");
            }
        } else {
            if !c.is_ascii() {
                return Err(format!("non-ASCII character {c:?} reached the MOBI text").into());
            }
            out.push(c as u8);
        }
    }
    for (pos, id) in fixups {
        let target = anchors.get(&id).ok_or_else(|| format!("MOBI link to unknown section {id}"))?;
        out[pos..pos + 10].copy_from_slice(format!("{target:010}").as_bytes());
    }
    Ok((out, anchors))
}

fn be16(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_be_bytes());
}
fn be32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_be_bytes());
}

fn exth(records: &[(u32, &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (kind, data) in records {
        be32(&mut body, *kind);
        be32(&mut body, data.len() as u32 + 8);
        body.extend_from_slice(data);
    }
    let mut v = Vec::new();
    v.extend_from_slice(b"EXTH");
    be32(&mut v, body.len() as u32 + 12);
    be32(&mut v, records.len() as u32);
    v.extend_from_slice(&body);
    while v.len() % 4 != 0 {
        v.push(0);
    }
    v
}

fn unix_seconds(y: i32, m: u8, d: u8) -> u64 {
    // Days from civil date (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    ((era * 146_097 + doe - 719_468) * 86_400) as u64
}

pub fn build(vol: &Volume, sections: &[Section], colophon: &[String]) -> Res<Built> {
    let (text, anchors) = resolve(&marked_html(vol, sections, colophon))?;
    let text_records: Vec<&[u8]> = text.chunks(RECORD_SIZE).collect();
    let n_text = text_records.len();
    let flis_index = (n_text + 1) as u32;
    let fcis_index = (n_text + 2) as u32;

    let (y, m, d) = vol.ymd()?;
    let palm_time = (unix_seconds(y, m, d) + PALM_EPOCH) as u32;
    let uid = u32::from_be_bytes(crate::model::sha256_hex(vol.slug.as_bytes()).as_bytes()[..4].try_into()?);

    // ---- record 0
    let title = vol.title.as_bytes();
    let ext = exth(&[
        (100, vol.author.as_bytes()),
        (503, title),
        (106, vol.date.as_bytes()),
        (103, vol.subtitle.as_bytes()),
        (524, vol.language.as_bytes()),
        (501, b"EBOK"),
    ]);
    let mut r0 = Vec::new();
    // PalmDOC header
    be16(&mut r0, 1); // no compression
    be16(&mut r0, 0);
    be32(&mut r0, text.len() as u32);
    be16(&mut r0, n_text as u16);
    be16(&mut r0, RECORD_SIZE as u16);
    be16(&mut r0, 0); // no encryption
    be16(&mut r0, 0);
    // MOBI header
    r0.extend_from_slice(b"MOBI");
    be32(&mut r0, MOBI_HEADER_LEN as u32);
    be32(&mut r0, 2); // Mobipocket book
    be32(&mut r0, 65001); // UTF-8
    be32(&mut r0, uid);
    be32(&mut r0, 6); // file version
    for _ in 0..10 {
        be32(&mut r0, 0xFFFF_FFFF); // no index records
    }
    be32(&mut r0, flis_index); // first non-book record
    be32(&mut r0, (16 + MOBI_HEADER_LEN + ext.len()) as u32); // title offset
    be32(&mut r0, title.len() as u32);
    be32(&mut r0, 0x0409); // en-US
    be32(&mut r0, 0);
    be32(&mut r0, 0);
    be32(&mut r0, 6); // minimum reader version
    be32(&mut r0, flis_index); // first image record (there are none)
    for _ in 0..4 {
        be32(&mut r0, 0); // no Huffman tables
    }
    be32(&mut r0, 0x50); // EXTH header present
    r0.extend_from_slice(&[0u8; 32]);
    be32(&mut r0, 0xFFFF_FFFF);
    be32(&mut r0, 0xFFFF_FFFF); // no DRM
    be32(&mut r0, 0);
    be32(&mut r0, 0);
    be32(&mut r0, 0);
    r0.extend_from_slice(&[0u8; 8]);
    be16(&mut r0, 1); // first text record
    be16(&mut r0, n_text as u16); // last text record
    be32(&mut r0, 1);
    be32(&mut r0, fcis_index);
    be32(&mut r0, 1);
    be32(&mut r0, flis_index);
    be32(&mut r0, 1);
    r0.extend_from_slice(&[0u8; 8]);
    be32(&mut r0, 0xFFFF_FFFF);
    be32(&mut r0, 0);
    be32(&mut r0, 0xFFFF_FFFF);
    be32(&mut r0, 0xFFFF_FFFF);
    be32(&mut r0, 0); // no trailing data on text records
    be32(&mut r0, 0xFFFF_FFFF); // no INDX record
    debug_assert_eq!(r0.len(), 16 + MOBI_HEADER_LEN);
    r0.extend_from_slice(&ext);
    r0.extend_from_slice(title);
    r0.extend_from_slice(&[0, 0]);
    while r0.len() % 4 != 0 {
        r0.push(0);
    }

    // ---- bookkeeping records
    let flis: Vec<u8> = [
        &b"FLIS"[..],
        &[0, 0, 0, 8, 0, 0x41, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 1, 0, 3, 0, 0, 0, 3, 0, 0, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF],
    ]
    .concat();
    let mut fcis = Vec::new();
    fcis.extend_from_slice(b"FCIS");
    for x in [0x14u32, 0x10, 1, 0, text.len() as u32, 0, 0x20, 8] {
        be32(&mut fcis, x);
    }
    fcis.extend_from_slice(&[0, 1, 0, 1, 0, 0, 0, 0]);
    let eof: Vec<u8> = vec![0xE9, 0x8E, 0x0D, 0x0A];

    let mut records: Vec<&[u8]> = vec![&r0];
    records.extend(text_records.iter().copied());
    records.push(&flis);
    records.push(&fcis);
    records.push(&eof);

    // ---- Palm database header
    let mut out = Vec::new();
    let mut name: Vec<u8> = vol
        .slug
        .bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' { b } else { b'_' })
        .take(31)
        .collect();
    name.resize(32, 0);
    out.extend_from_slice(&name);
    be16(&mut out, 0); // attributes
    be16(&mut out, 0); // version
    be32(&mut out, palm_time); // created
    be32(&mut out, palm_time); // modified
    be32(&mut out, 0); // last backup
    be32(&mut out, 0); // modification number
    be32(&mut out, 0); // app info
    be32(&mut out, 0); // sort info
    out.extend_from_slice(b"BOOKMOBI");
    be32(&mut out, (2 * records.len() - 1) as u32); // unique id seed
    be32(&mut out, 0); // next record list
    be16(&mut out, records.len() as u16);
    let mut offset = 78 + 8 * records.len() + 2;
    for (i, r) in records.iter().enumerate() {
        be32(&mut out, offset as u32);
        be32(&mut out, (2 * i) as u32); // attribute byte 0, then a 3-byte id
        offset += r.len();
    }
    be16(&mut out, 0);
    for r in &records {
        out.extend_from_slice(r);
    }

    Ok(Built { bytes: out, text_len: text.len(), text_records: n_text, anchors })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_resolve_to_anchor_offsets() {
        let marked = format!("ab<a filepos={LINK_OPEN}x{LINK_CLOSE}>go</a>cd{ANCHOR_OPEN}x{ANCHOR_CLOSE}<h1>");
        let (text, anchors) = resolve(&marked).unwrap();
        let s = String::from_utf8(text).unwrap();
        let pos = anchors["x"];
        assert!(s[pos..].starts_with("<h1>"));
        assert!(s.contains(&format!("filepos={pos:010}")));
    }

    #[test]
    fn dates_convert() {
        assert_eq!(unix_seconds(1970, 1, 1), 0);
        assert_eq!(unix_seconds(2026, 12, 20), 1_797_724_800);
    }
}
