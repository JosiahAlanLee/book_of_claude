//! Checks run on the finished files. Each one re-reads the bytes that were
//! written, so a writer that produces a broken file fails the build.

use crate::model::{Res, Section, Volume};
use crate::{epub, html, mobi, pdf};
use std::collections::HashSet;
use std::io::{Cursor, Read};

pub fn check_pdf(vol: &Volume, sections: &[Section], built: &pdf::Built) -> Res<Vec<String>> {
    let mut ok = Vec::new();
    let doc = lopdf::Document::load_mem(&built.bytes)?;
    let pages = doc.get_pages();
    if pages.len() != built.pages {
        return Err(format!("PDF: {} pages on re-read, {} typeset", pages.len(), built.pages).into());
    }
    ok.push(format!("{} pages", pages.len()));

    let [w, h] = vol.trim_pt;
    for (n, id) in &pages {
        // The media box may be inherited from a parent node.
        let mut cur = *id;
        let mut media = None;
        for _ in 0..16 {
            let dict = doc.get_dictionary(cur)?;
            if let Ok(m) = dict.get(b"MediaBox") {
                media = Some(m.clone());
                break;
            }
            match dict.get(b"Parent").and_then(|p| p.as_reference()) {
                Ok(p) => cur = p,
                Err(_) => break,
            }
        }
        let media = media.ok_or_else(|| format!("PDF page {n}: no media box"))?;
        let nums: Vec<f64> = media
            .as_array()?
            .iter()
            .map(|o| o.as_float().map(|f| f as f64).or_else(|_| o.as_i64().map(|i| i as f64)))
            .collect::<Result<_, _>>()?;
        if nums.len() != 4 || (nums[2] - nums[0] - w).abs() > 0.01 || (nums[3] - nums[1] - h).abs() > 0.01 {
            return Err(format!("PDF page {n}: media box {nums:?} is not the {w} x {h} pt trim").into());
        }
    }
    ok.push(format!("every leaf is {w} x {h} pt"));

    if built.start_pages.len() != sections.len() {
        return Err(format!(
            "PDF: found {} section openings, expected {}",
            built.start_pages.len(),
            sections.len()
        )
        .into());
    }
    for (s, p) in sections.iter().zip(&built.start_pages) {
        if p % 2 != 1 {
            return Err(format!("PDF: section {} opens on page {p}, a verso", s.id).into());
        }
    }
    if built.start_pages.windows(2).any(|w| w[0] >= w[1]) {
        return Err("PDF: sections are out of order".into());
    }
    ok.push(format!("all {} sections open on a recto, in order", sections.len()));
    Ok(ok)
}

pub fn check_epub(vol: &Volume, sections: &[Section], bytes: &[u8]) -> Res<Vec<String>> {
    let mut ok = Vec::new();
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;

    {
        let first = zip.by_index(0)?;
        if first.name() != "mimetype" || first.compression() != zip::CompressionMethod::Stored {
            return Err("EPUB: the first entry must be an uncompressed mimetype".into());
        }
    }
    let read = |zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str| -> Res<String> {
        let mut s = String::new();
        zip.by_name(name).map_err(|_| format!("EPUB: missing {name}"))?.read_to_string(&mut s)?;
        Ok(s)
    };
    if read(&mut zip, "mimetype")? != "application/epub+zip" {
        return Err("EPUB: wrong mimetype".into());
    }
    ok.push("mimetype entry is first and stored".to_string());

    let names: HashSet<String> = zip.file_names().map(String::from).collect();
    let opf = read(&mut zip, "OEBPS/content.opf")?;
    if !opf.contains(&epub::identifier(vol)) {
        return Err("EPUB: identifier missing from the package document".into());
    }

    // Every manifest item must exist, and every XML file must be well formed.
    let mut hrefs = Vec::new();
    let mut reader = quick_xml::Reader::from_str(&opf);
    loop {
        match reader.read_event()? {
            quick_xml::events::Event::Empty(e) | quick_xml::events::Event::Start(e) if e.name().as_ref() == b"item" => {
                for a in e.attributes() {
                    let a = a?;
                    if a.key.as_ref() == b"href" {
                        hrefs.push(String::from_utf8(a.value.to_vec())?);
                    }
                }
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    let mut links = 0usize;
    for href in &hrefs {
        let name = format!("OEBPS/{href}");
        if !names.contains(&name) {
            return Err(format!("EPUB: manifest lists {href}, which is not in the file").into());
        }
        if !(href.ends_with(".xhtml") || href.ends_with(".ncx")) {
            continue;
        }
        let text = read(&mut zip, &name)?;
        let mut r = quick_xml::Reader::from_str(&text);
        r.config_mut().check_end_names = true;
        loop {
            match r.read_event().map_err(|e| format!("EPUB: {href} is not well formed: {e}"))? {
                quick_xml::events::Event::Start(e) | quick_xml::events::Event::Empty(e) => {
                    for a in e.attributes() {
                        let a = a.map_err(|e| format!("EPUB: {href}: {e}"))?;
                        let key = a.key.as_ref();
                        if key != b"href" && key != b"src" {
                            continue;
                        }
                        let v = String::from_utf8(a.value.to_vec())?;
                        if v.contains("://") || v.starts_with("mailto:") {
                            continue;
                        }
                        links += 1;
                        let file = v.split('#').next().unwrap_or("");
                        if !names.contains(&format!("OEBPS/{file}")) {
                            return Err(format!("EPUB: {href} links to {v}, which is not in the file").into());
                        }
                    }
                }
                quick_xml::events::Event::Eof => break,
                _ => {}
            }
        }
    }
    ok.push(format!("{} manifest items present and well formed", hrefs.len()));
    ok.push(format!("{links} internal links resolve"));

    let nav = read(&mut zip, "OEBPS/nav.xhtml")?;
    for s in sections {
        if !nav.contains(&html::section_file(&s.id)) {
            return Err(format!("EPUB: section {} is missing from the contents", s.id).into());
        }
    }
    ok.push(format!("contents list all {} sections", sections.len()));
    Ok(ok)
}

fn u16_at(b: &[u8], o: usize) -> usize {
    u16::from_be_bytes([b[o], b[o + 1]]) as usize
}
fn u32_at(b: &[u8], o: usize) -> usize {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize
}

/// Re-reads the MOBI file the way a reader would: record table first, then
/// the headers, then the text stream rebuilt from its records.
pub fn check_mobi(vol: &Volume, sections: &[Section], built: &mobi::Built) -> Res<Vec<String>> {
    let b = &built.bytes;
    let mut ok = Vec::new();
    if b.len() < 78 || &b[60..68] != b"BOOKMOBI" {
        return Err("MOBI: not a Palm BOOK/MOBI database".into());
    }
    let n = u16_at(b, 76);
    let mut offs: Vec<usize> = (0..n).map(|i| u32_at(b, 78 + 8 * i)).collect();
    if offs.first() != Some(&(78 + 8 * n + 2)) || offs.windows(2).any(|w| w[0] >= w[1]) {
        return Err("MOBI: record table is not contiguous and increasing".into());
    }
    offs.push(b.len());
    let rec = |i: usize| &b[offs[i]..offs[i + 1]];
    ok.push(format!("{n} records, offsets increasing"));

    let r0 = rec(0);
    if &r0[16..20] != b"MOBI" || u16_at(r0, 0) != 1 {
        return Err("MOBI: record 0 lacks an uncompressed PalmDOC/MOBI header".into());
    }
    let text_len = u32_at(r0, 4);
    let n_text = u16_at(r0, 8);
    let header_len = u32_at(r0, 20);
    if u32_at(r0, 28) != 65001 {
        return Err("MOBI: text encoding is not UTF-8".into());
    }
    let name_off = u32_at(r0, 0x54);
    let name_len = u32_at(r0, 0x58);
    if &r0[name_off..name_off + name_len] != vol.title.as_bytes() {
        return Err("MOBI: title in record 0 does not match".into());
    }
    if &r0[16 + header_len..16 + header_len + 4] != b"EXTH" {
        return Err("MOBI: EXTH header is not where the MOBI header says".into());
    }
    if u16_at(r0, 0xC0) != 1 || u16_at(r0, 0xC2) != n_text {
        return Err("MOBI: first and last text record fields are wrong".into());
    }
    let flis = u32_at(r0, 0xD0);
    let fcis = u32_at(r0, 0xC8);
    if &rec(flis)[..4] != b"FLIS" || &rec(fcis)[..4] != b"FCIS" || rec(n - 1) != [0xE9, 0x8E, 0x0D, 0x0A] {
        return Err("MOBI: FLIS, FCIS or end-of-file record is misplaced".into());
    }
    ok.push("headers, title and bookkeeping records are consistent".to_string());

    let mut text = Vec::with_capacity(text_len);
    for i in 1..=n_text {
        if i < n_text && rec(i).len() != mobi::RECORD_SIZE {
            return Err(format!("MOBI: text record {i} is not {} bytes", mobi::RECORD_SIZE).into());
        }
        text.extend_from_slice(rec(i));
    }
    if text.len() != text_len || text_len != built.text_len || !text.is_ascii() {
        return Err("MOBI: text length or encoding does not match the header".into());
    }
    ok.push(format!("{text_len} bytes of ASCII text in {n_text} records"));

    // Every filepos must land on the heading it is meant to reach.
    let s = std::str::from_utf8(&text)?;
    let mut targets = 0usize;
    for (i, _) in s.match_indices("filepos=") {
        let pos: usize = s[i + 8..i + 18].parse().map_err(|_| "MOBI: malformed filepos")?;
        if !(s[pos..].starts_with("<h1>") || s[pos..].starts_with("<h2>")) {
            return Err(format!("MOBI: filepos {pos} does not land on a heading").into());
        }
        targets += 1;
    }
    for sec in sections {
        let pos = *built.anchors.get(&sec.id).ok_or("MOBI: section anchor missing")?;
        if !s[pos..].starts_with("<h1>") {
            return Err(format!("MOBI: section {} does not start with its heading", sec.id).into());
        }
    }
    ok.push(format!("{targets} internal links land on headings"));
    Ok(ok)
}
