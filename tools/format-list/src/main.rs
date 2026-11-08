//! Writes the format tables in `docs/formats.md` and the website's
//! `site/formats.json` from `slerp_formats::FORMATS`, so the lists readers see
//! are the one the thumbnailer, the desktop entry and the file association
//! manager are generated from.  `--check` fails instead when a file is out of
//! date.
//!
//! `docs/formats.md` is written by hand around the parts this program owns:
//! each opens with `<!-- format-list: KEY -->` and closes with
//! `<!-- /format-list -->`, where KEY is `intro` or a category's name, and
//! everything between the two is replaced.  The notes on what each reader
//! covers sit between them and are left alone.

use slerp_formats::{Category, FORMATS, Format, Thumbs};
use std::fmt::Write;
use std::path::Path;

const OPEN: &str = "<!-- format-list: ";
const CLOSE: &str = "<!-- /format-list -->";

fn main() {
    let check = std::env::args().any(|a| a == "--check");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap_or_default();
    let page = markdown(&read("docs/formats.md")).unwrap_or_else(|e| {
        eprintln!("docs/formats.md: {e}");
        std::process::exit(1);
    });
    let mut stale = false;
    for (name, text) in [("docs/formats.md", page), ("site/formats.json", json())] {
        let path = root.join(name);
        let current = read(name);
        if current == text {
            println!("{name} is up to date");
        } else if check {
            eprintln!("{name} is out of date: cargo run --manifest-path tools/format-list/Cargo.toml");
            stale = true;
        } else {
            std::fs::write(&path, text).unwrap_or_else(|e| panic!("can't write {name}: {e}"));
            println!("wrote {name}");
        }
    }
    if stale {
        std::process::exit(1);
    }
}

/// The page with every generated part rewritten.  Fails when a part is
/// unclosed, named twice or names no category, or when a category with
/// formats has no part, so a new category can't be left off the page.
fn markdown(page: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut seen: Vec<&str> = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let key_end = after.find(" -->").ok_or("a `<!-- format-list:` marker has no ` -->`")?;
        let key = &after[..key_end];
        let body = &after[key_end + " -->".len()..];
        let end = body.find(CLOSE).ok_or_else(|| format!("the \"{key}\" part has no `{CLOSE}`"))?;
        if body[..end].contains(OPEN) {
            return Err(format!("the \"{key}\" part has no `{CLOSE}` before the next part"));
        }
        if seen.contains(&key) {
            return Err(format!("there are two \"{key}\" parts"));
        }
        seen.push(key);
        let _ = write!(out, "{}{OPEN}{key} -->\n{}\n{CLOSE}", &rest[..start], part(key)?);
        rest = &body[end + CLOSE.len()..];
    }
    out.push_str(rest);
    let mut wanted = vec!["intro"];
    wanted.extend(Category::ALL.into_iter().filter(|&c| slerp_formats::in_category(c).next().is_some()).map(|c| c.name()));
    if let Some(missing) = wanted.into_iter().find(|k| !seen.contains(k)) {
        return Err(format!("no \"{missing}\" part: add `{OPEN}{missing} -->` and `{CLOSE}` where it belongs"));
    }
    Ok(out)
}

/// One generated part: the introduction, or a category's heading and table.
fn part(key: &str) -> Result<String, String> {
    let mut out = String::new();
    if key == "intro" {
        let thumbnails = FORMATS.iter().filter(|f| f.thumbnails == Thumbs::On).count();
        let _ = writeln!(
            out,
            "Slerp reads the {} formats below, in {} categories.  Each category starts with a table of its \
             formats, generated from the format table (`crates/formats/src/table.rs`) by `tools/format-list`, \
             and goes on to say what each reader covers and what it leaves out.  `slerp formats` prints the same \
             table, and `slerp associate --list` shows what handles each format on this computer.\n",
            FORMATS.len(),
            Category::ALL.len()
        );
        let _ = writeln!(
            out,
            "\"Thumbnails\" says whether Slerp makes file-manager thumbnails of the format unless the user changes \
             it ({thumbnails} formats).  They are off for ordinary pictures and documents the desktops already \
             preview; `slerp associate --thumbnails on <format>` or the viewer's Settings, File Types switches them \
             on.  Extensions in italics are only confirmed by looking inside the file, because unrelated files \
             share them."
        );
        return Ok(out);
    }
    let category = Category::ALL
        .into_iter()
        .find(|c| c.name() == key)
        .ok_or_else(|| format!("\"{key}\" is neither \"intro\" nor a category"))?;
    let _ = writeln!(out, "## {key}\n");
    out.push_str("| Format | Files | Thumbnails |\n|---|---|---|\n");
    for f in slerp_formats::in_category(category) {
        let _ = writeln!(out, "| {} | {} | {} |", escape(f.name), files(f), thumbs(f.thumbnails));
    }
    Ok(out)
}

/// The same list for the website's format search: the categories in order,
/// each with its formats' names, the extensions and name patterns they
/// claim, those confirmed by content, and whether thumbnails are on.
fn json() -> String {
    let mut out = String::from("{\"categories\": [\n");
    let mut first_category = true;
    for category in Category::ALL {
        let formats: Vec<&Format> = slerp_formats::in_category(category).collect();
        if formats.is_empty() {
            continue;
        }
        if !first_category {
            out.push_str(",\n");
        }
        first_category = false;
        let _ = writeln!(out, "  {{\"name\": {}, \"formats\": [", quote(category.name()));
        let rows: Vec<String> = formats
            .iter()
            .map(|f| {
                let mut files: Vec<String> = f.extensions().iter().map(|e| quote(&format!(".{e}"))).collect();
                for m in f.mime {
                    files.extend(m.patterns.iter().map(|p| quote(p)));
                }
                let by_content: Vec<String> = f.by_content.iter().map(|e| quote(&format!(".{e}"))).collect();
                format!(
                    "    {{\"name\": {}, \"files\": [{}], \"byContent\": [{}], \"thumbnails\": {}}}",
                    quote(f.name),
                    files.join(", "),
                    by_content.join(", "),
                    quote(thumbs(f.thumbnails))
                )
            })
            .collect();
        out.push_str(&rows.join(",\n"));
        out.push_str("\n  ]}");
    }
    out.push_str("\n]}\n");
    out
}

/// A JSON string literal.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The extensions and other name patterns a format claims, then those it
/// confirms by content.
fn files(f: &Format) -> String {
    let mut parts: Vec<String> = f.extensions().iter().map(|e| format!("`.{e}`")).collect();
    for m in f.mime {
        parts.extend(m.patterns.iter().map(|p| format!("`{p}`")));
    }
    parts.extend(f.by_content.iter().map(|e| format!("*`.{e}`*")));
    if parts.is_empty() { "by content".to_string() } else { parts.join(" ") }
}

fn thumbs(t: Thumbs) -> &'static str {
    match t {
        Thumbs::On => "on",
        Thumbs::Off => "off",
        Thumbs::Never => "none",
    }
}

fn escape(text: &str) -> String {
    text.replace('|', "\\|")
}
