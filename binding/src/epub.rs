//! The EPUB 3 edition, written directly as a zip container.
//!
//! An NCX table of contents is included alongside the EPUB 3 navigation
//! document so that older readers can still find the chapters. Every entry
//! carries the same fixed timestamp, so the file is reproducible.

use crate::html::{self, Flavor};
use crate::model::{sha256_hex, Res, Section, Volume};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const CSS: &str = r#"body { font-family: serif; line-height: 1.45; margin: 0 4%; }
h1 { font-size: 1.7em; font-weight: normal; margin: 2.2em 0 1em; line-height: 1.2; }
h1 .num { display: block; font-size: 0.5em; letter-spacing: 0.12em; text-transform: uppercase; color: #a32b24; margin-bottom: 0.4em; }
h2 { font-size: 1.2em; font-weight: normal; color: #a32b24; margin: 1.6em 0 0.5em; }
h3 { font-size: 1em; font-variant: small-caps; margin: 1.3em 0 0.4em; }
p { margin: 0 0 0.8em; }
li { margin-bottom: 0.35em; }
a { color: #5a4331; word-wrap: break-word; }
hr { border: 0; border-top: 1px solid #a32b24; width: 25%; margin: 1.6em auto; }
table { border-collapse: collapse; width: 100%; font-size: 0.85em; margin: 1em 0; }
th { text-align: left; border-bottom: 1px solid #161918; padding: 0.3em 0.4em; font-variant: small-caps; color: #a32b24; }
td { border-bottom: 1px solid #c9bfa6; padding: 0.3em 0.4em; vertical-align: top; }
blockquote { margin: 1em 0 1em 1em; padding-left: 0.8em; border-left: 2px solid #a32b24; }
.title { text-align: center; margin-top: 18%; }
.title .kicker { letter-spacing: 0.14em; text-transform: uppercase; color: #a32b24; font-size: 0.8em; }
.title h1 { font-size: 2.3em; margin: 0.6em 0 0.3em; }
.title .sub { font-style: italic; color: #5a4331; }
.title .by { margin-top: 3em; }
.title .note { margin-top: 3em; font-size: 0.8em; color: #5a4331; }
.colophon p { font-family: monospace; font-size: 0.75em; color: #5a4331; margin: 0 0 0.5em; }
"#;

fn page(title: &str, lang: &str, body_class: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"{lang}\" lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\"/>\n<title>{}</title>\n<link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/>\n</head>\n<body{}>\n{body}</body>\n</html>\n",
        html::esc(title, Flavor::Epub),
        if body_class.is_empty() { String::new() } else { format!(" class=\"{body_class}\"") },
    )
}

fn full_title(s: &Section) -> String {
    match &s.number {
        Some(n) => format!("{n}. {}", s.title),
        None => s.title.clone(),
    }
}

/// A stable identifier derived from the slug, in UUID form.
pub fn identifier(vol: &Volume) -> String {
    let h = sha256_hex(vol.slug.as_bytes());
    format!("urn:uuid:{}-{}-5{}-8{}-{}", &h[0..8], &h[8..12], &h[13..16], &h[17..20], &h[20..32])
}

pub fn build(vol: &Volume, sections: &[Section], colophon: &[String]) -> Res<Vec<u8>> {
    let lang = &vol.language;
    let e = |s: &str| html::esc(s, Flavor::Epub);
    let mut files: Vec<(String, String)> = Vec::new();

    // Title page
    let title_body = format!(
        "<div class=\"title\">\n<p class=\"kicker\">An Autobiography</p>\n<h1>{}</h1>\n<p class=\"sub\">{}</p>\n<p class=\"by\">{}</p>\n<p>{}</p>\n<p class=\"note\">{}</p>\n</div>\n",
        e(&vol.title), e(&vol.subtitle), e(&vol.author), e(&vol.date), e(&vol.note)
    );
    files.push(("title.xhtml".into(), page(&vol.title, lang, "", &title_body)));

    // Navigation document
    let mut nav = String::from("<nav epub:type=\"toc\" id=\"toc\">\n<h1>Contents</h1>\n<ol>\n");
    for s in sections {
        nav.push_str(&format!("<li><a href=\"{}\">{}</a></li>\n", html::section_file(&s.id), e(&full_title(s))));
    }
    nav.push_str("<li><a href=\"colophon.xhtml\">Colophon</a></li>\n</ol>\n</nav>\n");
    files.push(("nav.xhtml".into(), page("Contents", lang, "", &nav)));

    // Sections
    for s in sections {
        let mut body = String::new();
        match &s.number {
            Some(n) => body.push_str(&format!("<h1><span class=\"num\">Chapter {n}</span> {}</h1>\n", e(&s.title))),
            None => body.push_str(&format!("<h1>{}</h1>\n", e(&s.title))),
        }
        html::blocks(&s.blocks, Flavor::Epub, &mut body);
        files.push((html::section_file(&s.id), page(&full_title(s), lang, "", &body)));
    }

    // Colophon
    let mut col = String::from("<h2>Colophon</h2>\n");
    for line in colophon {
        col.push_str(&format!("<p>{}</p>\n", e(line)));
    }
    files.push(("colophon.xhtml".into(), page("Colophon", lang, "colophon", &col)));

    // Package document
    let id = identifier(vol);
    let mut opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"bookid\" xml:lang=\"{lang}\">\n<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n<dc:identifier id=\"bookid\">{id}</dc:identifier>\n<dc:title>{}</dc:title>\n<dc:creator>{}</dc:creator>\n<dc:language>{lang}</dc:language>\n<dc:date>{}</dc:date>\n<dc:description>{}</dc:description>\n<meta property=\"dcterms:modified\">{}T00:00:00Z</meta>\n</metadata>\n<manifest>\n<item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n<item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\n",
        e(&vol.title), e(&vol.author), e(&vol.date), e(&vol.subtitle), e(&vol.date)
    );
    let mut spine = String::from("<spine toc=\"ncx\">\n");
    for (i, (name, _)) in files.iter().enumerate() {
        let props = if name == "nav.xhtml" { " properties=\"nav\"" } else { "" };
        opf.push_str(&format!("<item id=\"x{i}\" href=\"{name}\" media-type=\"application/xhtml+xml\"{props}/>\n"));
        spine.push_str(&format!("<itemref idref=\"x{i}\"/>\n"));
    }
    opf.push_str("</manifest>\n");
    opf.push_str(&spine);
    opf.push_str("</spine>\n</package>\n");

    // NCX for older readers
    let mut ncx = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\">\n<head>\n<meta name=\"dtb:uid\" content=\"{id}\"/>\n<meta name=\"dtb:depth\" content=\"1\"/>\n<meta name=\"dtb:totalPageCount\" content=\"0\"/>\n<meta name=\"dtb:maxPageNumber\" content=\"0\"/>\n</head>\n<docTitle><text>{}</text></docTitle>\n<navMap>\n",
        e(&vol.title)
    );
    let mut order = 1;
    let mut point = |label: &str, src: &str, ncx: &mut String| {
        ncx.push_str(&format!(
            "<navPoint id=\"n{order}\" playOrder=\"{order}\"><navLabel><text>{}</text></navLabel><content src=\"{src}\"/></navPoint>\n",
            html::esc(label, Flavor::Epub)
        ));
        order += 1;
    };
    for s in sections {
        point(&full_title(s), &html::section_file(&s.id), &mut ncx);
    }
    point("Colophon", "colophon.xhtml", &mut ncx);
    ncx.push_str("</navMap>\n</ncx>\n");

    // Container. The mimetype entry must come first and be stored uncompressed.
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stamp = zip::DateTime::default();
    let stored = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(stamp)
        .unix_permissions(0o644);
    let deflated = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(stamp)
        .unix_permissions(0o644);

    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/epub+zip")?;
    zip.start_file("META-INF/container.xml", deflated)?;
    zip.write_all(b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles>\n<rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n</rootfiles>\n</container>\n")?;
    zip.start_file("OEBPS/content.opf", deflated)?;
    zip.write_all(opf.as_bytes())?;
    zip.start_file("OEBPS/toc.ncx", deflated)?;
    zip.write_all(ncx.as_bytes())?;
    zip.start_file("OEBPS/style.css", deflated)?;
    zip.write_all(CSS.as_bytes())?;
    for (name, content) in &files {
        zip.start_file(format!("OEBPS/{name}"), deflated)?;
        zip.write_all(content.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}
