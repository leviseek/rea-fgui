use fgui_xml::{normalize, parse, stats, to_json, write_canonical, write_raw, Stats};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Serialize)]
struct FileReport {
    path: String,
    bytes: usize,
    elements: usize,
    attrs: usize,
    depth: usize,
    parse_us: u128,
    raw_ok: bool,
    canonical_reparses: bool,
    canonical_bytes_equal: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct Totals {
    files: usize,
    bytes: usize,
    elements: usize,
    attrs: usize,
    max_depth: usize,
    parse_ms_total: f64,
    raw_ok: usize,
    canonical_reparses_ok: usize,
    canonical_bytes_equal: usize,
}

#[derive(Serialize)]
struct Output {
    roots: Vec<String>,
    totals: Totals,
    files: Vec<FileReport>,
}

fn collect(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(root) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("xml") {
            out.push(p);
        }
    }
}

fn main() {
    let mut roots: Vec<String> = Vec::new();
    let mut dump: Option<String> = None;
    let mut emit: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => roots.push(args.next().expect("--root needs a value")),
            "--dump" => dump = args.next(),
            "--emit-raw" => emit = args.next(),
            other => panic!("unknown argument: {other}"),
        }
    }
    if roots.is_empty() {
        eprintln!("usage: roundtrip --root <dir> [--root <dir>...] [--dump out.json]");
        eprintln!("（roundtrip 是语料级字节/语义回归工具，不是编辑器。）");
        eprintln!("  想启动编辑器：跑同目录的 rea.exe，或项目里的 node scripts/start-editor.mjs");
        std::process::exit(2);
    }

    let mut files: Vec<PathBuf> = Vec::new();
    for r in &roots {
        collect(Path::new(r), &mut files);
    }
    files.sort();

    let mut reports = Vec::new();
    let mut dump_map = serde_json::Map::new();
    let mut totals = Totals {
        files: 0,
        bytes: 0,
        elements: 0,
        attrs: 0,
        max_depth: 0,
        parse_ms_total: 0.0,
        raw_ok: 0,
        canonical_reparses_ok: 0,
        canonical_bytes_equal: 0,
    };

    for (idx, path) in files.iter().enumerate() {
        let bytes = std::fs::read(path).unwrap_or_default();
        let text = match std::str::from_utf8(&bytes) {
            Ok(t) => t,
            Err(e) => {
                reports.push(FileReport {
                    path: path.display().to_string(),
                    bytes: bytes.len(),
                    elements: 0,
                    attrs: 0,
                    depth: 0,
                    parse_us: 0,
                    raw_ok: false,
                    canonical_reparses: false,
                    canonical_bytes_equal: false,
                    error: Some(format!("not utf-8: {e}")),
                });
                continue;
            }
        };

        let t0 = Instant::now();
        let parsed = parse(text);
        let parse_us = t0.elapsed().as_micros();
        totals.parse_ms_total += parse_us as f64 / 1000.0;

        match parsed {
            Ok(doc) => {
                let raw = write_raw(&doc);
                let raw_ok = raw == text;
                if let Some(dir) = &emit {
                    let _ = std::fs::create_dir_all(dir);
                    let name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("file.xml");
                    let _ = std::fs::write(format!("{dir}/{idx:04}_{name}"), &raw);
                }
                let canon = write_canonical(&doc);
                let canon_ok = parse(&canon)
                    .map(|d2| normalize(&d2.root) == normalize(&doc.root))
                    .unwrap_or(false);
                let canon_bytes_equal = canon == text;
                let s: Stats = stats(&doc, bytes.len());

                totals.files += 1;
                totals.bytes += bytes.len();
                totals.elements += s.elements;
                totals.attrs += s.attrs;
                totals.max_depth = totals.max_depth.max(s.max_depth);
                if raw_ok {
                    totals.raw_ok += 1;
                }
                if canon_ok {
                    totals.canonical_reparses_ok += 1;
                }
                if canon_bytes_equal {
                    totals.canonical_bytes_equal += 1;
                }

                if dump.is_some() {
                    dump_map.insert(path.display().to_string(), to_json(&doc));
                }
                reports.push(FileReport {
                    path: path.display().to_string(),
                    bytes: bytes.len(),
                    elements: s.elements,
                    attrs: s.attrs,
                    depth: s.max_depth,
                    parse_us,
                    raw_ok,
                    canonical_reparses: canon_ok,
                    canonical_bytes_equal: canon_bytes_equal,
                    error: None,
                });
            }
            Err(e) => {
                reports.push(FileReport {
                    path: path.display().to_string(),
                    bytes: bytes.len(),
                    elements: 0,
                    attrs: 0,
                    depth: 0,
                    parse_us,
                    raw_ok: false,
                    canonical_reparses: false,
                    canonical_bytes_equal: false,
                    error: Some(e.to_string()),
                });
            }
        }
    }

    let out = Output {
        roots,
        totals,
        files: reports,
    };
    if let Some(path) = dump {
        let payload = serde_json::json!({
            "summary": out,
            "semantics": serde_json::Value::Object(dump_map),
        });
        std::fs::write(&path, serde_json::to_vec_pretty(&payload).unwrap()).unwrap();
    }

    println!(
        "files={} bytes={} elements={} attrs={} depth={} parse={:.2}ms raw_ok={}/{} canon_reparse={}/{} canon_byte_equal={}",
        out.totals.files,
        out.totals.bytes,
        out.totals.elements,
        out.totals.attrs,
        out.totals.max_depth,
        out.totals.parse_ms_total,
        out.totals.raw_ok,
        out.totals.files,
        out.totals.canonical_reparses_ok,
        out.totals.files,
        out.totals.canonical_bytes_equal,
    );
    if std::env::var("DIAG").is_ok() {
        for (shown, f) in out
            .files
            .iter()
            .filter(|f| !f.raw_ok || !f.canonical_reparses)
            .enumerate()
        {
            if shown >= 6 {
                break;
            }
            let bytes = std::fs::read(&f.path).unwrap_or_default();
            let Ok(text) = std::str::from_utf8(&bytes) else {
                continue;
            };
            if let Ok(doc) = fgui_xml::parse(text) {
                let raw = fgui_xml::write_raw(&doc);
                let canon = fgui_xml::write_canonical(&doc);
                println!(
                    "--- {} raw_ok={} canon={}",
                    f.path, f.raw_ok, f.canonical_reparses
                );
                if !f.raw_ok {
                    let at = raw
                        .bytes()
                        .zip(text.bytes())
                        .position(|(a, b)| a != b)
                        .unwrap_or(raw.len().min(text.len()));
                    println!(
                        "  raw diff at {at}: orig={:?} gen={:?}",
                        text.get(at.saturating_sub(30)..(at + 30).min(text.len())),
                        raw.get(at.saturating_sub(30)..(at + 30).min(raw.len()))
                    );
                }
                if let Ok(d2) = fgui_xml::parse(&canon) {
                    let a = fgui_xml::normalize(&doc.root);
                    let b = fgui_xml::normalize(&d2.root);
                    if a != b {
                        println!("  canon mismatch: {}", first_diff(&a, &b, "root"));
                    }
                }
            }
        }
    }

    for f in out
        .files
        .iter()
        .filter(|f| !f.raw_ok || !f.canonical_reparses)
    {
        println!(
            "FAIL {} raw_ok={} canon={} err={:?}",
            f.path, f.raw_ok, f.canonical_reparses, f.error
        );
    }
    if out.totals.raw_ok != out.totals.files || out.totals.canonical_reparses_ok != out.totals.files
    {
        std::process::exit(1);
    }
}

fn first_diff(a: &fgui_xml::Element, b: &fgui_xml::Element, path: &str) -> String {
    if a.name != b.name {
        return format!("{path}: name {:?} vs {:?}", a.name, b.name);
    }
    if a.attrs.len() != b.attrs.len() {
        return format!("{path}: attr count {} vs {}", a.attrs.len(), b.attrs.len());
    }
    for (x, y) in a.attrs.iter().zip(b.attrs.iter()) {
        if x.name != y.name || x.value != y.value {
            return format!(
                "{path}: attr {} = {:?} vs {} = {:?}",
                x.name, x.value, y.name, y.value
            );
        }
    }
    if a.children.len() != b.children.len() {
        return format!(
            "{path}: child count {} vs {} ({} vs {})",
            a.children.len(),
            b.children.len(),
            a.children.first().map(describe).unwrap_or_default(),
            b.children.first().map(describe).unwrap_or_default()
        );
    }
    for (x, y) in a.children.iter().zip(b.children.iter()) {
        match (x, y) {
            (fgui_xml::Node::Elem(ex), fgui_xml::Node::Elem(ey)) => {
                let r = first_diff(ex, ey, &format!("{path}/{}", ex.name));
                if !r.is_empty() {
                    return r;
                }
            }
            (fgui_xml::Node::Text(tx), fgui_xml::Node::Text(ty)) => {
                if tx != ty {
                    return format!("{path}: text {:?} vs {:?}", tx, ty);
                }
            }
            (x, y) => {
                return format!("{path}: node kind {} vs {}", describe(x), describe(y));
            }
        }
    }
    String::new()
}

fn describe(n: &fgui_xml::Node) -> String {
    match n {
        fgui_xml::Node::Elem(e) => format!("<{}>", e.name),
        fgui_xml::Node::Text(t) => format!("text {:?}", &t[..t.len().min(20)]),
        _ => "other".into(),
    }
}
