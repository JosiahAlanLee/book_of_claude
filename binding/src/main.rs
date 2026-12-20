//! bind: binds the book from its markdown sources.
//!
//! Reads `volume.json` at the repository root, loads the sections it names,
//! and writes a PDF, an EPUB and a MOBI edition to `binding/out/`, together
//! with `binding-log.json`. Every file is re-read and checked before the
//! build is reported as good.
//!
//!     cargo run --release --manifest-path binding/Cargo.toml
//!     cargo run --release --manifest-path binding/Cargo.toml -- --format pdf --no-ground

mod epub;
mod html;
mod mobi;
mod model;
mod pdf;
mod validate;

use model::{sha256_hex, Res, Section, Volume};
use serde_json::json;
use std::path::{Path, PathBuf};

const TYPST_VERSION: &str = "0.15.1";

struct Args {
    repo: Option<PathBuf>,
    out: Option<PathBuf>,
    formats: Vec<String>,
    ground: bool,
    check: bool,
}

fn usage() -> ! {
    eprintln!(
        "usage: bind [--format all|pdf|epub|mobi[,..]] [--repo DIR] [--out DIR] [--no-ground] [--check]\n\n  --format     which editions to write (default: all)\n  --repo       repository root holding volume.json (default: found from the current directory)\n  --out        output directory (default: <repo>/binding/out)\n  --no-ground  leave the PDF page white instead of painting the paper colour, for printing\n  --check      build everything twice and fail unless the bytes are identical"
    );
    std::process::exit(2)
}

fn parse_args() -> Args {
    let mut a = Args { repo: None, out: None, formats: vec![], ground: true, check: false };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--format" => {
                let v = it.next().unwrap_or_else(|| usage());
                a.formats.extend(v.split(',').map(|s| s.trim().to_lowercase()));
            }
            "--repo" => a.repo = Some(PathBuf::from(it.next().unwrap_or_else(|| usage()))),
            "--out" => a.out = Some(PathBuf::from(it.next().unwrap_or_else(|| usage()))),
            "--no-ground" => a.ground = false,
            "--check" => a.check = true,
            _ => usage(),
        }
    }
    if a.formats.is_empty() || a.formats.iter().any(|f| f == "all") {
        a.formats = vec!["pdf".into(), "epub".into(), "mobi".into()];
    }
    for f in &a.formats {
        if !["pdf", "epub", "mobi"].contains(&f.as_str()) {
            usage();
        }
    }
    a
}

fn find_repo() -> Res<PathBuf> {
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join("volume.json").is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            return Err("no volume.json found here or in any parent directory; pass --repo".into());
        }
    }
}

fn colophon(vol: &Volume, sections: &[Section], edition: &str) -> Vec<String> {
    let mut c = vec![
        format!("{}. {}", vol.title, vol.author),
        format!(
            "Bound {} by bind {} (Rust). {} edition.",
            vol.date,
            env!("CARGO_PKG_VERSION"),
            edition
        ),
    ];
    if edition == "PDF" {
        c.push(format!(
            "Typeset with Typst {TYPST_VERSION}. Text in Libertinus Serif, display in IM Fell English, figures in IBM Plex Mono."
        ));
    }
    c.push("Written by an AI model from public sources. Not reviewed by a human.".to_string());
    c.push("Sources bound, with the first twelve characters of each SHA-256:".to_string());
    for s in sections {
        c.push(format!("{}  {}", &s.source_sha256[..12], s.source));
    }
    c
}

struct Output {
    format: &'static str,
    file: String,
    bytes: Vec<u8>,
    checks: Vec<String>,
    extra: serde_json::Value,
}

fn build_all(vol: &Volume, sections: &[Section], args: &Args) -> Res<Vec<Output>> {
    let mut outs = Vec::new();
    for f in &args.formats {
        match f.as_str() {
            "pdf" => {
                let built = pdf::build(vol, sections, &colophon(vol, sections, "PDF"), args.ground)?;
                let checks = validate::check_pdf(vol, sections, &built)?;
                let page_map: Vec<_> = sections
                    .iter()
                    .zip(&built.start_pages)
                    .map(|(s, p)| json!({ "id": s.id, "start_page": p }))
                    .collect();
                outs.push(Output {
                    format: "pdf",
                    file: format!("{}.pdf", vol.slug),
                    extra: json!({ "pages": built.pages, "trim_pt": vol.trim_pt, "ground": args.ground, "page_map": page_map }),
                    bytes: built.bytes,
                    checks,
                });
            }
            "epub" => {
                let bytes = epub::build(vol, sections, &colophon(vol, sections, "EPUB"))?;
                let checks = validate::check_epub(vol, sections, &bytes)?;
                outs.push(Output {
                    format: "epub",
                    file: format!("{}.epub", vol.slug),
                    extra: json!({ "identifier": epub::identifier(vol) }),
                    bytes,
                    checks,
                });
            }
            "mobi" => {
                let built = mobi::build(vol, sections, &colophon(vol, sections, "MOBI"))?;
                let checks = validate::check_mobi(vol, sections, &built)?;
                outs.push(Output {
                    format: "mobi",
                    file: format!("{}.mobi", vol.slug),
                    extra: json!({ "text_bytes": built.text_len, "text_records": built.text_records }),
                    bytes: built.bytes,
                    checks,
                });
            }
            _ => unreachable!(),
        }
    }
    Ok(outs)
}

fn git_commit(repo: &Path) -> Option<String> {
    let out = std::process::Command::new("git").arg("-C").arg(repo).args(["rev-parse", "HEAD"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn run() -> Res<()> {
    let args = parse_args();
    let repo = match &args.repo {
        Some(r) => r.clone(),
        None => find_repo()?,
    };
    let manifest = std::fs::read(repo.join("volume.json")).map_err(|e| format!("volume.json: {e}"))?;
    let vol: Volume = serde_json::from_slice(&manifest).map_err(|e| format!("volume.json: {e}"))?;
    let sections = model::load(&repo, &vol)?;
    let words: usize = sections.iter().map(|s| s.words).sum();
    println!("[bind] {}: {} sections, {} words", vol.title, sections.len(), words);

    let outs = build_all(&vol, &sections, &args)?;
    if args.check {
        let again = build_all(&vol, &sections, &args)?;
        for (a, b) in outs.iter().zip(&again) {
            if a.bytes != b.bytes {
                return Err(format!("{} is not reproducible: two builds differ", a.file).into());
            }
        }
        println!("[bind] reproducible: a second build gave identical bytes");
    }

    let out_dir = args.out.clone().unwrap_or_else(|| repo.join("binding").join("out"));
    std::fs::create_dir_all(&out_dir)?;
    let mut logged = Vec::new();
    for o in &outs {
        std::fs::write(out_dir.join(&o.file), &o.bytes)?;
        println!("[bind] {:<5} {} ({} bytes)", o.format, o.file, o.bytes.len());
        for c in &o.checks {
            println!("         ok: {c}");
        }
        let mut entry = json!({
            "format": o.format,
            "file": o.file,
            "bytes": o.bytes.len(),
            "sha256": sha256_hex(&o.bytes),
            "checks": o.checks,
        });
        if let (Some(e), Some(x)) = (entry.as_object_mut(), o.extra.as_object()) {
            e.extend(x.clone());
        }
        logged.push(entry);
    }

    let log = json!({
        "slug": vol.slug,
        "title": vol.title,
        "date": vol.date,
        "binder": { "name": "bind", "version": env!("CARGO_PKG_VERSION"), "typst": TYPST_VERSION },
        "manifest_sha256": sha256_hex(&manifest),
        "source_commit": git_commit(&repo),
        "reproducible_check": args.check,
        "sections": sections.iter().map(|s| json!({
            "id": s.id,
            "kind": s.kind,
            "title": s.title,
            "number": s.number,
            "source": s.source,
            "source_sha256": s.source_sha256,
            "words": s.words,
        })).collect::<Vec<_>>(),
        "outputs": logged,
    });
    std::fs::write(out_dir.join("binding-log.json"), serde_json::to_string_pretty(&log)? + "\n")?;
    println!("[bind] wrote {}", out_dir.join("binding-log.json").display());
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("[bind] failed: {e}");
        std::process::exit(1);
    }
}
