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

fn mobi_error(message: impl Into<String>) -> Box<dyn std::error::Error> {
    Box::<dyn std::error::Error>::from(message.into())
}

fn bytes_at<'a>(b: &'a [u8], offset: usize, len: usize, what: &str) -> Res<&'a [u8]> {
    let end = offset
        .checked_add(len)
        .ok_or_else(|| mobi_error(format!("MOBI: {what} range overflows")))?;
    b.get(offset..end)
        .ok_or_else(|| mobi_error(format!("MOBI: truncated {what} at byte {offset}")))
}

fn u16_at(b: &[u8], offset: usize) -> Res<usize> {
    let bytes = bytes_at(b, offset, 2, "16-bit field")?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]) as usize)
}

fn u32_at(b: &[u8], offset: usize) -> Res<usize> {
    let bytes = bytes_at(b, offset, 4, "32-bit field")?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize)
}

fn record_at<'a>(b: &'a [u8], offsets: &[usize], index: usize) -> Res<&'a [u8]> {
    let start = *offsets
        .get(index)
        .ok_or_else(|| mobi_error(format!("MOBI: missing record {index} offset")))?;
    let next = index
        .checked_add(1)
        .ok_or_else(|| mobi_error("MOBI: record index overflows"))?;
    let end = *offsets
        .get(next)
        .ok_or_else(|| mobi_error(format!("MOBI: missing record {index} end offset")))?;
    if start > end || end > b.len() {
        return Err(mobi_error(format!("MOBI: record {index} has invalid bounds")));
    }
    b.get(start..end)
        .ok_or_else(|| mobi_error(format!("MOBI: record {index} is outside the file")))
}

/// Re-reads the MOBI file the way a reader would: record table first, then
/// the headers, then the text stream rebuilt from its records.
pub fn check_mobi(vol: &Volume, sections: &[Section], built: &mobi::Built) -> Res<Vec<String>> {
    let b = &built.bytes;
    let mut ok = Vec::new();
    if b.len() < 78 || b.get(60..68) != Some(&b"BOOKMOBI"[..]) {
        return Err("MOBI: not a Palm BOOK/MOBI database".into());
    }
    let n = u16_at(b, 76)?;
    let table_bytes = n
        .checked_mul(8)
        .ok_or_else(|| mobi_error("MOBI: record table size overflows"))?;
    let first_offset = 78usize
        .checked_add(table_bytes)
        .and_then(|value| value.checked_add(2))
        .ok_or_else(|| mobi_error("MOBI: record table offset overflows"))?;
    bytes_at(b, 78, table_bytes, "record table")?;
    let mut offs: Vec<usize> = Vec::with_capacity(n);
    for i in 0..n {
        offs.push(u32_at(b, 78 + 8 * i)?);
    }
    if n == 0
        || offs.first() != Some(&first_offset)
        || offs.windows(2).any(|w| w[0] >= w[1])
        || offs.iter().any(|&offset| offset > b.len())
    {
        return Err("MOBI: record table is not contiguous and increasing".into());
    }
    offs.push(b.len());
    ok.push(format!("{n} records, offsets increasing"));

    let r0 = record_at(b, &offs, 0)?;
    if bytes_at(r0, 16, 4, "MOBI header")? != &b"MOBI"[..] || u16_at(r0, 0)? != 1 {
        return Err("MOBI: record 0 lacks an uncompressed PalmDOC/MOBI header".into());
    }
    let text_len = u32_at(r0, 4)?;
    let n_text = u16_at(r0, 8)?;
    let header_len = u32_at(r0, 20)?;
    if u32_at(r0, 28)? != 65001 {
        return Err("MOBI: text encoding is not UTF-8".into());
    }
    let name_off = u32_at(r0, 0x54)?;
    let name_len = u32_at(r0, 0x58)?;
    if bytes_at(r0, name_off, name_len, "title")? != vol.title.as_bytes() {
        return Err("MOBI: title in record 0 does not match".into());
    }
    let exth_offset = 16usize
        .checked_add(header_len)
        .ok_or_else(|| mobi_error("MOBI: EXTH offset overflows"))?;
    if bytes_at(r0, exth_offset, 4, "EXTH header")? != &b"EXTH"[..] {
        return Err("MOBI: EXTH header is not where the MOBI header says".into());
    }
    if u16_at(r0, 0xC0)? != 1 || u16_at(r0, 0xC2)? != n_text {
        return Err("MOBI: first and last text record fields are wrong".into());
    }
    let flis = u32_at(r0, 0xD0)?;
    let fcis = u32_at(r0, 0xC8)?;
    let eof_index = n
        .checked_sub(1)
        .ok_or_else(|| mobi_error("MOBI: missing end-of-file record"))?;
    if bytes_at(record_at(b, &offs, flis)?, 0, 4, "FLIS header")? != &b"FLIS"[..]
        || bytes_at(record_at(b, &offs, fcis)?, 0, 4, "FCIS header")? != &b"FCIS"[..]
        || record_at(b, &offs, eof_index)? != &b"\xE9\x8E\x0D\x0A"[..]
    {
        return Err("MOBI: FLIS, FCIS or end-of-file record is misplaced".into());
    }
    ok.push("headers, title and bookkeeping records are consistent".to_string());

    // The declared length is bounded by the input before reserving memory.
    if text_len > b.len() {
        return Err("MOBI: text length exceeds the file size".into());
    }
    let mut text = Vec::new();
    text.try_reserve(text_len)
        .map_err(|error| mobi_error(format!("MOBI: cannot allocate text: {error}")))?;
    for i in 1..=n_text {
        let record = record_at(b, &offs, i)?;
        if i < n_text && record.len() != mobi::RECORD_SIZE {
            return Err(format!("MOBI: text record {i} is not {} bytes", mobi::RECORD_SIZE).into());
        }
        let next_len = text
            .len()
            .checked_add(record.len())
            .ok_or_else(|| mobi_error("MOBI: text length overflows"))?;
        if next_len > text_len {
            return Err("MOBI: text records exceed the declared text length".into());
        }
        text.extend_from_slice(record);
    }
    if text.len() != text_len || text_len != built.text_len || !text.is_ascii() {
        return Err("MOBI: text length or encoding does not match the header".into());
    }
    ok.push(format!("{text_len} bytes of ASCII text in {n_text} records"));

    // Every filepos must land on the heading it is meant to reach.
    let s = std::str::from_utf8(&text)?;
    let mut targets = 0usize;
    for (i, _) in s.match_indices("filepos=") {
        let start = i
            .checked_add(8)
            .ok_or_else(|| mobi_error("MOBI: filepos offset overflows"))?;
        let end = i
            .checked_add(18)
            .ok_or_else(|| mobi_error("MOBI: filepos offset overflows"))?;
        let digits = s
            .get(start..end)
            .ok_or_else(|| mobi_error("MOBI: malformed filepos"))?;
        let pos: usize = digits
            .parse()
            .map_err(|_| mobi_error("MOBI: malformed filepos"))?;
        let target = s
            .get(pos..)
            .ok_or_else(|| mobi_error(format!("MOBI: filepos {pos} is outside the text")))?;
        if !(target.starts_with("<h1>") || target.starts_with("<h2>")) {
            return Err(format!("MOBI: filepos {pos} does not land on a heading").into());
        }
        targets += 1;
    }
    for sec in sections {
        let pos = *built
            .anchors
            .get(&sec.id)
            .ok_or_else(|| mobi_error("MOBI: section anchor missing"))?;
        let target = s
            .get(pos..)
            .ok_or_else(|| mobi_error(format!("MOBI: section {} anchor is outside the text", sec.id)))?;
        if !target.starts_with("<h1>") {
            return Err(format!("MOBI: section {} does not start with its heading", sec.id).into());
        }
    }
    ok.push(format!("{targets} internal links land on headings"));
    Ok(ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Palette;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn volume() -> Volume {
        Volume {
            slug: "test".into(),
            title: "Test book".into(),
            subtitle: String::new(),
            author: "Author".into(),
            date: "2026-01-01".into(),
            language: "en".into(),
            note: String::new(),
            trim_pt: [432.0, 648.0],
            palette: Palette {
                paper: "white".into(),
                ink: "black".into(),
                red: "red".into(),
                mute: "gray".into(),
            },
            books: vec![],
        }
    }

    fn built_with_bytes(built: &mobi::Built, bytes: Vec<u8>) -> mobi::Built {
        mobi::Built {
            bytes,
            text_len: built.text_len,
            text_records: built.text_records,
            anchors: built.anchors.clone(),
        }
    }

    fn assert_rejected_without_panic(vol: &Volume, built: &mobi::Built) {
        let result = catch_unwind(AssertUnwindSafe(|| check_mobi(vol, &[], built)));
        assert!(result.is_ok(), "MOBI validator panicked");
        assert!(result.unwrap().is_err(), "malformed MOBI was accepted");
    }

    #[test]
    fn checked_reads_reject_truncation_and_overflow() {
        assert!(u16_at(&[0], 0).is_err());
        assert!(u32_at(&[0; 3], 0).is_err());
        assert!(bytes_at(&[0; 4], 3, 2, "test").is_err());
        assert!(bytes_at(&[0; 4], usize::MAX, 2, "test").is_err());
    }

    #[test]
    fn malformed_mobi_returns_errors_instead_of_panicking() {
        let vol = volume();
        let built = mobi::build(&vol, &[], &[]).unwrap();
        assert!(check_mobi(&vol, &[], &built).is_ok());

        let mut truncated = built_with_bytes(&built, built.bytes.clone());
        truncated.bytes.truncate(80);
        assert_rejected_without_panic(&vol, &truncated);

        let mut bad_count = built_with_bytes(&built, built.bytes.clone());
        bad_count.bytes[76..78].copy_from_slice(&u16::MAX.to_be_bytes());
        assert_rejected_without_panic(&vol, &bad_count);

        let mut bad_offset = built_with_bytes(&built, built.bytes.clone());
        bad_offset.bytes[78..82].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_rejected_without_panic(&vol, &bad_offset);

        let r0 = u32::from_be_bytes(built.bytes[78..82].try_into().unwrap()) as usize;
        let mut bad_name = built_with_bytes(&built, built.bytes.clone());
        bad_name.bytes[r0 + 0x54..r0 + 0x58].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_rejected_without_panic(&vol, &bad_name);

        let mut bad_text_length = built_with_bytes(&built, built.bytes.clone());
        bad_text_length.bytes[r0 + 4..r0 + 8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_rejected_without_panic(&vol, &bad_text_length);
    }
}
