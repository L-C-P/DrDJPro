//! Build the offline HTML and native reader from the same chapter sources.
use std::{env, fmt::Write, fs, path::PathBuf};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// Chapters use headings, one paragraph per line, bullets and numbered instructions.
// A numbered item keeps its original value even when a new procedure starts at 1.
fn list_item(line: &str) -> Option<(&'static str, Option<u32>, &str)> {
    if let Some(item) = line.strip_prefix("- ") {
        return Some(("ul", None, item));
    }
    let (number, item) = line.split_once(". ")?;
    Some(("ol", Some(number.parse().ok()?), item))
}

fn chapter(stem: &str, title: &str, lines: &[&str], topics: &str, back: &str) -> String {
    let title = escape(title);
    let mut sections = String::new();
    let mut body = String::new();
    let mut section_number = 0;
    let mut list = None;
    for &line in lines.iter().filter(|line| !line.is_empty()) {
        let item = list_item(line);
        let next_list = item.map(|(tag, _, _)| tag);
        if next_list != list {
            if let Some(tag) = list {
                writeln!(body, "</{tag}>").unwrap();
            }
            if let Some(tag) = next_list {
                writeln!(body, "<{tag}>").unwrap();
            }
            list = next_list;
        }
        if let Some((_, number, text)) = item {
            let value = number
                .map(|n| format!(" value=\"{n}\""))
                .unwrap_or_default();
            writeln!(body, "<li{value}>{}</li>", escape(text)).unwrap();
        } else if let Some(heading) = line.strip_prefix("## ") {
            section_number += 1;
            let anchor = format!("{stem}-{section_number}");
            let heading = escape(heading);
            writeln!(sections, "<li><a href=\"#{anchor}\">{heading}</a></li>").unwrap();
            writeln!(body, "<h3 id=\"{anchor}\">{heading}</h3>").unwrap();
        } else {
            writeln!(body, "<p>{}</p>", escape(line)).unwrap();
        }
    }
    if let Some(tag) = list {
        writeln!(body, "</{tag}>").unwrap();
    }
    format!("<section id=\"{stem}\"><h2>{title}</h2>\n<nav aria-label=\"{topics} {title}\"><ul>{sections}</ul></nav>\n{body}\n<a href=\"#inhalt\">{back}</a></section>\n")
}

pub fn generate() {
    for (language, folder, topics, back) in [
        ("de", "res/help", "Themen in", "Zum Inhaltsverzeichnis"),
        ("es", "res/help/es", "Temas de", "Volver al índice"),
        ("en", "res/help/en", "Topics in", "Back to contents"),
    ] {
        generate_language(language, folder, topics, back);
    }
}

fn generate_language(language: &str, folder: &str, topics: &str, back: &str) {
    let dir = format!("{folder}/chapters");
    let template_path = format!("{folder}/index.html");
    println!("cargo:rerun-if-changed={dir}");
    println!("cargo:rerun-if-changed={template_path}");
    let mut paths: Vec<_> = fs::read_dir(dir)
        .expect("read handbook directory")
        .map(|entry| entry.expect("read handbook directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "the handbook needs at least one chapter");
    let mut toc = String::new();
    let mut html = String::new();
    let mut native = String::from("pub(super) const CHAPTERS: &[(&str, &str)] = &[\n");
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("UTF-8 chapter filename");
        assert!(
            stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
            "invalid chapter anchor: {stem}"
        );
        let contents = fs::read_to_string(&path).expect("read handbook chapter");
        let mut lines = contents
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim);
        let title = lines
            .next()
            .and_then(|s| s.strip_prefix("# "))
            .expect("missing chapter title");
        let lines: Vec<_> = lines.collect();
        writeln!(toc, "<li><a href=\"#{stem}\">{}</a></li>", escape(title)).unwrap();
        html.push_str(&chapter(stem, title, &lines, topics, back));
        let text = lines
            .iter()
            .map(|line| line.strip_prefix("## ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        writeln!(native, "({title:?}, {:?}),", text.trim()).unwrap();
    }
    native.push_str("];\n");
    let template = fs::read_to_string(template_path).expect("read handbook template");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(
        out.join(format!("handbook-{language}.html")),
        template
            .replace("{{TOC}}", &toc)
            .replace("{{CHAPTERS}}", &html),
    )
    .expect("write HTML handbook");
    fs::write(out.join(format!("handbook-{language}.rs")), native).expect("write native handbook");
}
