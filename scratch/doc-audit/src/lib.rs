//! Relative-link and anchor check for Markdown and HTML.
//!
//! Heading anchors follow the GitHub slug rules (lowercase, drop
//! punctuation, spaces become hyphens, duplicates get `-1`, `-2`, ...).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Inline,
    Image,
    Html,
    Reference,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkKind::Inline => "inline",
            LinkKind::Image => "image",
            LinkKind::Html => "html",
            LinkKind::Reference => "reference",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    MissingFile,
    MissingAnchor,
    AnchorCase,
    EscapesRepo,
    IsDirectory,
    EmptyLink,
    SeqAddress,
    LineFragment,
}

impl Class {
    pub fn as_str(self) -> &'static str {
        match self {
            Class::MissingFile => "missing-file",
            Class::MissingAnchor => "missing-anchor",
            Class::AnchorCase => "anchor-case",
            Class::EscapesRepo => "escapes-repo",
            Class::IsDirectory => "directory",
            Class::EmptyLink => "empty-link",
            Class::SeqAddress => "seq-address",
            Class::LineFragment => "line-fragment",
        }
    }

    pub fn is_problem(self) -> bool {
        !matches!(self, Class::SeqAddress | Class::LineFragment)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub class: Class,
    pub kind: LinkKind,
    pub target: String,
    pub resolved: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateAnchor {
    pub path: String,
    pub line: u32,
    pub base: String,
    pub assigned: String,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub files_md: u32,
    pub files_html: u32,
    pub links_checked: u32,
    pub external_skipped: u32,
    pub problems: Vec<Finding>,
    pub notes: Vec<Finding>,
    pub duplicates: Vec<DuplicateAnchor>,
    pub read_errors: Vec<String>,
}

pub fn slug(input: &str) -> String {
    let lower = input.to_lowercase();
    let trimmed = lower.trim();
    let mut out = String::new();
    for c in trimmed.chars() {
        if (c as u32) <= 0x1f {
            continue;
        }
        if is_slug_special(c) {
            continue;
        }
        if c.is_whitespace() {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    out
}

fn is_slug_special(c: char) -> bool {
    matches!(
        c,
        '\\' | '\'' | '!' | '"' | '#' | '$' | '%' | '&' | '(' | ')' | '*' | '+' | ',' | '.'
            | '/' | ':' | ';' | '<' | '=' | '>' | '?' | '@' | '[' | ']' | '^' | '`' | '{'
            | '|' | '}' | '~'
    ) || ('\u{2000}'..='\u{206F}').contains(&c)
        || ('\u{2E00}'..='\u{2E7F}').contains(&c)
}

/// A workshop seq address, not a file path. First segment is two digits.
pub fn looks_like_seq(path: &str) -> bool {
    if path.contains('/') || path.contains('\\') {
        return false;
    }
    let lower = path.to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".md", ".html", ".htm", ".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".pdf",
        ".css", ".js", ".json", ".txt", ".csv", ".rs", ".toml", ".yml", ".yaml", ".lock",
    ];
    if EXTS.iter().any(|e| lower.ends_with(e)) {
        return false;
    }
    let segs: Vec<&str> = path.split('.').collect();
    if segs.len() < 2 {
        return false;
    }
    if segs[0].len() != 2 || !segs[0].chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    segs.iter().all(|s| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

struct AnchorBuild {
    ids: BTreeSet<String>,
    duplicates: Vec<DuplicateAnchor>,
    seen: HashMap<String, u32>,
}

impl AnchorBuild {
    fn new() -> Self {
        Self {
            ids: BTreeSet::new(),
            duplicates: Vec::new(),
            seen: HashMap::new(),
        }
    }

    fn add_exact(&mut self, id: &str) {
        if !id.is_empty() {
            self.ids.insert(id.to_string());
        }
    }

    fn add_heading(&mut self, path: &str, line: u32, visible: &str) {
        let base = slug(visible);
        let mut assigned = base.clone();
        let n = self.seen.entry(base.clone()).or_insert(0);
        if *n > 0 {
            assigned = format!("{base}-{n}");
            self.duplicates.push(DuplicateAnchor {
                path: path.to_string(),
                line,
                base: base.clone(),
                assigned: assigned.clone(),
            });
        }
        *n += 1;
        // A later heading can naturally slug to a suffix we already
        // assigned. Keep walking until the id is free, matching github-slugger.
        while self.ids.contains(&assigned) {
            let n = self.seen.entry(base.clone()).or_insert(0);
            assigned = format!("{base}-{n}");
            *n += 1;
            self.duplicates.push(DuplicateAnchor {
                path: path.to_string(),
                line,
                base: base.clone(),
                assigned: assigned.clone(),
            });
        }
        self.ids.insert(assigned);
    }
}

struct RawLink {
    line: u32,
    kind: LinkKind,
    destination: String,
}

pub fn check_root(root: &Path) -> Report {
    let mut report = Report::default();
    let mut files = Vec::new();
    collect_files(root, root, &mut files, &mut report.read_errors);
    files.sort();
    for path in files {
        let rel = match path.strip_prefix(root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                report
                    .read_errors
                    .push(format!("{rel}: {e}"));
                continue;
            }
        };
        let is_html = rel.to_ascii_lowercase().ends_with(".html")
            || rel.to_ascii_lowercase().ends_with(".htm");
        if is_html {
            report.files_html += 1;
        } else {
            report.files_md += 1;
        }
        let (links, anchors) = if is_html {
            scan_html(&rel, &text)
        } else {
            scan_markdown(&rel, &text)
        };
        report.duplicates.extend(anchors.duplicates);
        check_file(&rel, &path, root, &links, &anchors.ids, &mut report);
    }
    report.problems.sort_by(|a, b| {
        (&a.path, a.line, a.class, &a.target).cmp(&(&b.path, b.line, b.class, &b.target))
    });
    report.notes.sort_by(|a, b| (&a.path, a.line, &a.target).cmp(&(&b.path, b.line, &b.target)));
    report
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            errors.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    for ent in rd.flatten() {
        let path = ent.path();
        let name = ent.file_name();
        let name = name.to_string_lossy();
        if name == ".git" || name == "target" || name == "node_modules" || name == ".next" {
            continue;
        }
        let ft = match ent.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            // Generated checker output is not a source document.
            if path.ends_with("scratch/doc-audit/out") || name == "out" && dir.ends_with("doc-audit")
            {
                continue;
            }
            collect_files(root, &path, out, errors);
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".md") || lower.ends_with(".html") || lower.ends_with(".htm") {
            out.push(path);
        }
    }
}

fn check_file(
    rel: &str,
    abs: &Path,
    root: &Path,
    links: &[RawLink],
    anchors: &BTreeSet<String>,
    report: &mut Report,
) {
    let parent = abs.parent().unwrap_or(root);
    for link in links {
        let dest = link.destination.trim();
        if dest.is_empty() {
            report.links_checked += 1;
            report.problems.push(Finding {
                path: rel.to_string(),
                line: link.line,
                class: Class::EmptyLink,
                kind: link.kind,
                target: link.destination.clone(),
                resolved: String::new(),
                detail: "empty destination".into(),
            });
            continue;
        }
        if is_external(dest) {
            report.external_skipped += 1;
            continue;
        }
        report.links_checked += 1;
        let (path_part, frag) = split_target(dest);
        if path_part.is_empty() {
            check_anchor(
                rel,
                link,
                rel,
                frag.as_deref(),
                anchors,
                report,
            );
            continue;
        }
        if looks_like_seq(&path_part) {
            // Still a problem if a real file of that name exists? No:
            // a missing seq-shaped target is not a file link.
            let resolved = resolve_rel(root, parent, &path_part);
            if let Ok(p) = &resolved {
                if p.is_file() {
                    // A real file won. Fall through by not continuing.
                } else {
                    report.notes.push(Finding {
                        path: rel.to_string(),
                        line: link.line,
                        class: Class::SeqAddress,
                        kind: link.kind,
                        target: link.destination.clone(),
                        resolved: String::new(),
                        detail: "seq address, not checked as a file".into(),
                    });
                    continue;
                }
            } else {
                report.notes.push(Finding {
                    path: rel.to_string(),
                    line: link.line,
                    class: Class::SeqAddress,
                    kind: link.kind,
                    target: link.destination.clone(),
                    resolved: String::new(),
                    detail: "seq address, not checked as a file".into(),
                });
                continue;
            }
        }
        match resolve_rel(root, parent, &path_part) {
            Err(escaped) => {
                report.problems.push(Finding {
                    path: rel.to_string(),
                    line: link.line,
                    class: Class::EscapesRepo,
                    kind: link.kind,
                    target: link.destination.clone(),
                    resolved: escaped,
                    detail: "path walks out of the repo".into(),
                });
            }
            Ok(full) => {
                let shown = full
                    .strip_prefix(root)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| full.display().to_string());
                if full.is_file() {
                    if let Some(fragment) = frag.as_deref() {
                        let target_anchors = anchors_of_file(&full);
                        check_anchor(rel, link, &shown, Some(fragment), &target_anchors, report);
                    }
                } else if full.is_dir() {
                    report.problems.push(Finding {
                        path: rel.to_string(),
                        line: link.line,
                        class: Class::IsDirectory,
                        kind: link.kind,
                        target: link.destination.clone(),
                        resolved: shown,
                        detail: "points at a folder, not a file".into(),
                    });
                } else if looks_like_seq(&path_part) {
                    report.notes.push(Finding {
                        path: rel.to_string(),
                        line: link.line,
                        class: Class::SeqAddress,
                        kind: link.kind,
                        target: link.destination.clone(),
                        resolved: String::new(),
                        detail: "seq address, not checked as a file".into(),
                    });
                } else {
                    report.problems.push(Finding {
                        path: rel.to_string(),
                        line: link.line,
                        class: Class::MissingFile,
                        kind: link.kind,
                        target: link.destination.clone(),
                        resolved: shown,
                        detail: "file is not there".into(),
                    });
                }
            }
        }
    }
}

fn anchors_of_file(path: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let name = path.to_string_lossy();
    let is_html = name.to_ascii_lowercase().ends_with(".html")
        || name.to_ascii_lowercase().ends_with(".htm");
    if is_html {
        scan_html("", &text).1.ids
    } else {
        scan_markdown("", &text).1.ids
    }
}

fn check_anchor(
    rel: &str,
    link: &RawLink,
    target_shown: &str,
    frag: Option<&str>,
    anchors: &BTreeSet<String>,
    report: &mut Report,
) {
    let Some(frag) = frag else {
        return;
    };
    if frag.is_empty() {
        return;
    }
    if is_line_fragment(frag) {
        report.notes.push(Finding {
            path: rel.to_string(),
            line: link.line,
            class: Class::LineFragment,
            kind: link.kind,
            target: link.destination.clone(),
            resolved: target_shown.to_string(),
            detail: format!("line fragment `{frag}` is not a heading id"),
        });
        return;
    }
    if anchors.contains(frag) {
        return;
    }
    let lower = frag.to_lowercase();
    if anchors.contains(&lower) || anchors.iter().any(|a| a.eq_ignore_ascii_case(frag)) {
        report.problems.push(Finding {
            path: rel.to_string(),
            line: link.line,
            class: Class::AnchorCase,
            kind: link.kind,
            target: link.destination.clone(),
            resolved: target_shown.to_string(),
            detail: format!("anchor `{frag}` differs only by case"),
        });
        return;
    }
    report.problems.push(Finding {
        path: rel.to_string(),
        line: link.line,
        class: Class::MissingAnchor,
        kind: link.kind,
        target: link.destination.clone(),
        resolved: target_shown.to_string(),
        detail: format!("no anchor `{frag}`"),
    });
}

fn is_line_fragment(frag: &str) -> bool {
    let rest = frag.strip_prefix('L').unwrap_or(frag);
    // GitHub line anchors look like L10 or L10-L20. Require the L prefix.
    if !frag.starts_with('L') {
        return false;
    }
    let mut parts = rest.split('-');
    let Some(a) = parts.next() else {
        return false;
    };
    if a.is_empty() || !a.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    match parts.next() {
        None => true,
        Some(b) => {
            let b = b.strip_prefix('L').unwrap_or("");
            !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()) && parts.next().is_none()
        }
    }
}

fn is_external(dest: &str) -> bool {
    let d = dest.trim();
    if d.starts_with("//") {
        return true;
    }
    let Some((scheme, _)) = d.split_once(':') else {
        return false;
    };
    if scheme.len() <= 1 {
        return false;
    }
    scheme.chars().all(|c| c.is_ascii_alphabetic())
}

fn split_target(dest: &str) -> (String, Option<String>) {
    let dest = decode_entities(dest.trim());
    let (before_query, _) = dest.split_once('?').unwrap_or((&dest, ""));
    let (path, frag) = match before_query.split_once('#') {
        Some((p, f)) => (p, Some(percent_decode(f))),
        None => (before_query, None),
    };
    let path = percent_decode(path.trim());
    let path = path.trim_matches(|c| c == '<' || c == '>').to_string();
    (path, frag)
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (from_hex(b[i + 1]), from_hex(b[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn resolve_rel(root: &Path, parent: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = rel.replace('\\', "/");
    let from_root = rel.starts_with('/');
    let mut stack: Vec<String> = Vec::new();
    if !from_root {
        if let Ok(suffix) = parent.strip_prefix(root) {
            for c in suffix.components() {
                if let Component::Normal(s) = c {
                    stack.push(s.to_string_lossy().into_owned());
                }
            }
        }
    }
    for seg in rel.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            if stack.pop().is_none() {
                return Err(rel);
            }
        } else {
            stack.push(seg.to_string());
        }
    }
    let mut full = root.to_path_buf();
    for s in &stack {
        full.push(s);
    }
    Ok(full)
}

struct Scan {
    links: Vec<RawLink>,
    anchors: AnchorBuild,
    defs: HashMap<String, (u32, String)>,
    ref_uses: Vec<(u32, LinkKind, String)>,
}

fn finish(mut scan: Scan) -> (Vec<RawLink>, AnchorBuild) {
    for (line, kind, id) in scan.ref_uses {
        let key = norm_label(&id);
        if let Some((_, dest)) = scan.defs.get(&key) {
            scan.links.push(RawLink {
                line,
                kind,
                destination: dest.clone(),
            });
        }
    }
    (scan.links, scan.anchors)
}

fn norm_label(s: &str) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in s.trim().chars() {
        if c.is_whitespace() {
            space = true;
            continue;
        }
        if space && !out.is_empty() {
            out.push(' ');
        }
        space = false;
        out.extend(c.to_lowercase());
    }
    out
}

fn scan_markdown(path: &str, text: &str) -> (Vec<RawLink>, AnchorBuild) {
    let mut scan = Scan {
        links: Vec::new(),
        anchors: AnchorBuild::new(),
        defs: HashMap::new(),
        ref_uses: Vec::new(),
    };
    let b = text.as_bytes();
    let mut i = 0;
    let mut line = 1u32;
    let mut fence: Option<(u8, usize)> = None;
    while i < b.len() {
        if b[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if fence.is_some() {
            if line_start(b, i) {
                let (close, _info, next) = fence_at(b, i);
                if let Some((ch, n)) = close {
                    if fence == Some((ch, n)) || matches!(fence, Some((c, need)) if c == ch && n >= need)
                    {
                        // Closing fence must be at least as long, same char, no info.
                        let (_ch, nlen, info, after) = fence_parts(b, i);
                        if info.is_empty() && nlen >= fence.unwrap().1 && _ch == fence.unwrap().0 {
                            fence = None;
                            i = after;
                            continue;
                        }
                    }
                }
                let _ = next;
            }
            i += 1;
            continue;
        }
        if line_start(b, i) {
            if let Some((ch, nlen)) = opening_fence(b, i) {
                fence = Some((ch, nlen));
                // Skip the rest of the fence marker line.
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if let Some(def) = reference_def(b, i, line) {
                scan.defs.insert(norm_label(&def.label), (line, def.dest));
                i = def.end;
                continue;
            }
            if let Some((visible, custom, end)) = heading_at(b, i) {
                if let Some(id) = custom {
                    scan.anchors.add_exact(&id);
                    let vis = visible_heading(&visible);
                    if !vis.is_empty() {
                        scan.anchors.add_heading(path, line, &vis);
                    }
                } else {
                    let vis = visible_heading(&visible);
                    if !vis.is_empty() {
                        scan.anchors.add_heading(path, line, &vis);
                    }
                }
                i = end;
                continue;
            }
        }
        if b[i] == b'<' && comment_at(b, i) {
            i = skip_comment(b, i, &mut line);
            continue;
        }
        if b[i] == b'<' && script_or_style_at(b, i) {
            i = skip_script_or_style(b, i, &mut line);
            continue;
        }
        if b[i] == b'`' {
            i = skip_code_span(b, i, &mut line);
            continue;
        }
        if b[i] == b'<' {
            if let Some((end, dest)) = html_url_attr(b, i) {
                if !dest.is_empty() {
                    scan.links.push(RawLink {
                        line,
                        kind: if dest_is_probably_image(&dest) {
                            LinkKind::Image
                        } else {
                            LinkKind::Html
                        },
                        destination: dest,
                    });
                }
                // Also pick up ids on the same tag below.
                i = end;
                continue;
            }
            if let Some(id) = html_id_at(b, i) {
                scan.anchors.add_exact(&id);
            }
        }
        if b[i] == b'!' || b[i] == b'[' {
            if let Some(parsed) = parse_md_link(b, i, line) {
                match parsed.body {
                    Body::Dest(dest) => {
                        scan.links.push(RawLink {
                            line,
                            kind: if parsed.image { LinkKind::Image } else { LinkKind::Inline },
                            destination: dest,
                        });
                    }
                    Body::Ref(id) => {
                        scan.ref_uses.push((
                            line,
                            if parsed.image { LinkKind::Image } else { LinkKind::Reference },
                            id,
                        ));
                    }
                }
                i = parsed.end;
                continue;
            }
        }
        i += 1;
    }
    let (links, mut anchors) = finish(scan);
    // Also harvest ids that the tag walker skipped when it consumed a tag
    // for its href. A second lightweight pass keeps id= on those tags.
    harvest_ids_outside_code(text, &mut anchors);
    (links, anchors)
}

fn scan_html(path: &str, text: &str) -> (Vec<RawLink>, AnchorBuild) {
    let mut scan = Scan {
        links: Vec::new(),
        anchors: AnchorBuild::new(),
        defs: HashMap::new(),
        ref_uses: Vec::new(),
    };
    let b = text.as_bytes();
    let mut i = 0;
    let mut line = 1u32;
    while i < b.len() {
        if b[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b[i] == b'<' && comment_at(b, i) {
            i = skip_comment(b, i, &mut line);
            continue;
        }
        if b[i] == b'<' && script_or_style_at(b, i) {
            i = skip_script_or_style(b, i, &mut line);
            continue;
        }
        if b[i] == b'<' {
            if let Some(id) = html_id_at(b, i) {
                scan.anchors.add_exact(&id);
            }
            if let Some((end, dest)) = html_url_attr(b, i) {
                scan.links.push(RawLink {
                    line,
                    kind: LinkKind::Html,
                    destination: dest,
                });
                i = end;
                continue;
            }
        }
        i += 1;
    }
    let _ = path;
    finish(scan)
}

fn harvest_ids_outside_code(text: &str, anchors: &mut AnchorBuild) {
    // Ids inside code fences are not real anchors. Reuse the fence walker.
    let b = text.as_bytes();
    let mut i = 0;
    let mut fence: Option<(u8, usize)> = None;
    while i < b.len() {
        if fence.is_some() && line_start(b, i) {
            let (_ch, nlen, info, after) = fence_parts(b, i);
            if _ch != 0 && info.is_empty() && nlen >= fence.unwrap().1 && _ch == fence.unwrap().0 {
                fence = None;
                i = after;
                continue;
            }
        }
        if fence.is_none() && line_start(b, i) {
            if let Some((ch, nlen)) = opening_fence(b, i) {
                fence = Some((ch, nlen));
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
        }
        if fence.is_none() && b[i] == b'`' {
            let mut line = 1u32;
            i = skip_code_span(b, i, &mut line);
            continue;
        }
        if fence.is_none() && b[i] == b'<' && comment_at(b, i) {
            let mut line = 1u32;
            i = skip_comment(b, i, &mut line);
            continue;
        }
        if fence.is_none() && b[i] == b'<' {
            if let Some(id) = html_id_at(b, i) {
                anchors.add_exact(&id);
            }
        }
        i += 1;
    }
}

fn line_start(b: &[u8], i: usize) -> bool {
    i == 0 || b[i - 1] == b'\n'
}

fn opening_fence(b: &[u8], i: usize) -> Option<(u8, usize)> {
    let (ch, nlen, _info, _after) = fence_parts(b, i);
    if nlen >= 3 && (ch == b'`' || ch == b'~') {
        Some((ch, nlen))
    } else {
        None
    }
}

fn fence_at(b: &[u8], i: usize) -> (Option<(u8, usize)>, bool, usize) {
    let (ch, nlen, info, after) = fence_parts(b, i);
    if nlen >= 3 {
        (Some((ch, nlen)), info.is_empty(), after)
    } else {
        (None, false, i)
    }
}

/// Returns (marker char, marker len, info string, index after this line's marker start line end).
fn fence_parts(b: &[u8], i: usize) -> (u8, usize, String, usize) {
    let mut j = i;
    let mut indent = 0;
    while j < b.len() && (b[j] == b' ' || b[j] == b'\t') && indent < 3 {
        indent += 1;
        j += 1;
    }
    if j >= b.len() || (b[j] != b'`' && b[j] != b'~') {
        return (0, 0, String::new(), i);
    }
    let ch = b[j];
    let start = j;
    while j < b.len() && b[j] == ch {
        j += 1;
    }
    let nlen = j - start;
    let mut info = String::new();
    while j < b.len() && b[j] != b'\n' {
        info.push(b[j] as char);
        j += 1;
    }
    (ch, nlen, info.trim().to_string(), j)
}

struct Def {
    label: String,
    dest: String,
    end: usize,
}

fn reference_def(b: &[u8], i: usize, _line: u32) -> Option<Def> {
    let mut j = i;
    let mut indent = 0;
    while j < b.len() && b[j] == b' ' && indent < 4 {
        indent += 1;
        j += 1;
    }
    if j >= b.len() || b[j] != b'[' {
        return None;
    }
    // Footnotes are not link definitions.
    if j + 1 < b.len() && b[j + 1] == b'^' {
        return None;
    }
    let label_start = j + 1;
    let mut k = label_start;
    while k < b.len() && b[k] != b']' && b[k] != b'\n' {
        k += 1;
    }
    if k >= b.len() || b[k] != b']' || k + 1 >= b.len() || b[k + 1] != b':' {
        return None;
    }
    let label = String::from_utf8_lossy(&b[label_start..k]).into_owned();
    if label.is_empty() {
        return None;
    }
    let mut d = k + 2;
    while d < b.len() && (b[d] == b' ' || b[d] == b'\t') {
        d += 1;
    }
    if d >= b.len() || b[d] == b'\n' {
        return None;
    }
    let (dest, end) = read_dest_loose(b, d)?;
    Some(Def { label, dest, end })
}

fn read_dest_loose(b: &[u8], d: usize) -> Option<(String, usize)> {
    if d < b.len() && b[d] == b'<' {
        let mut k = d + 1;
        while k < b.len() && b[k] != b'>' && b[k] != b'\n' {
            k += 1;
        }
        if k >= b.len() || b[k] != b'>' {
            return None;
        }
        let dest = String::from_utf8_lossy(&b[d + 1..k]).into_owned();
        return Some((dest, skip_rest_of_def_line(b, k + 1)));
    }
    let mut k = d;
    while k < b.len() && b[k] != b' ' && b[k] != b'\t' && b[k] != b'\n' {
        k += 1;
    }
    if k == d {
        return None;
    }
    let dest = String::from_utf8_lossy(&b[d..k]).into_owned();
    Some((dest, skip_rest_of_def_line(b, k)))
}

fn skip_rest_of_def_line(b: &[u8], mut k: usize) -> usize {
    while k < b.len() && b[k] != b'\n' {
        k += 1;
    }
    k
}

fn heading_at(b: &[u8], i: usize) -> Option<(String, Option<String>, usize)> {
    let mut j = i;
    let mut quote_depth = 0;
    loop {
        let mut t = j;
        let mut indent = 0;
        while t < b.len() && b[t] == b' ' && indent < 3 {
            indent += 1;
            t += 1;
        }
        if t < b.len() && b[t] == b'>' && quote_depth < 6 {
            quote_depth += 1;
            j = t + 1;
            if j < b.len() && b[j] == b' ' {
                j += 1;
            }
            continue;
        }
        j = t;
        break;
    }
    if j >= b.len() || b[j] != b'#' {
        return None;
    }
    let mut hashes = 0;
    while j < b.len() && b[j] == b'#' && hashes < 6 {
        hashes += 1;
        j += 1;
    }
    if hashes == 0 || hashes > 6 {
        return None;
    }
    if j >= b.len() || (b[j] != b' ' && b[j] != b'\t') {
        return None;
    }
    while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
        j += 1;
    }
    let start = j;
    while j < b.len() && b[j] != b'\n' {
        j += 1;
    }
    let mut raw = String::from_utf8_lossy(&b[start..j]).into_owned();
    raw = trim_atx_close(&raw);
    let custom = custom_id(&raw);
    if let Some(id) = &custom {
        if let Some(pos) = raw.rfind("{#") {
            raw = raw[..pos].trim().to_string();
            let _ = id;
        }
    }
    Some((raw, custom, j))
}

fn trim_atx_close(s: &str) -> String {
    let t = s.trim_end();
    let hash = t.trim_end_matches('#').trim_end();
    // Only strip closing hashes when the line ended with them and a space
    // separated them, or the whole remainder was hashes.
    if t.ends_with('#') && (hash.len() < t.len()) {
        let cut = t.len() - t.trim_end_matches('#').len();
        if cut > 0 {
            let before = &t[..t.len() - cut];
            if before.ends_with(' ') || before.ends_with('\t') || before.is_empty() {
                return before.trim().to_string();
            }
        }
    }
    t.to_string()
}

fn custom_id(s: &str) -> Option<String> {
    let t = s.trim_end();
    let open = t.rfind("{#")?;
    if !t[open..].ends_with('}') {
        return None;
    }
    let id = &t[open + 2..t.len() - 1];
    if id.is_empty() || id.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    Some(id.to_string())
}

fn visible_heading(raw: &str) -> String {
    let s = strip_html_tags(&replace_md_links(raw));
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'`' {
            let mut line = 1;
            let n = run_len(b, i);
            let end = skip_code_span(b, i, &mut line);
            let inner_end = end.saturating_sub(n);
            let inner_start = i + n;
            if inner_end > inner_start && inner_end <= b.len() {
                out.push_str(&String::from_utf8_lossy(&b[inner_start..inner_end]));
            }
            if end <= i {
                break;
            }
            i = end;
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        if ch != '*' {
            out.push(ch);
        }
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

fn replace_md_links(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'!' || b[i] == b'[' {
            if let Some(parsed) = parse_md_link(b, i, 1) {
                out.push_str(&parsed.text);
                i = parsed.end;
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        if c == '<' {
            in_tag = true;
            continue;
        }
        if c == '>' && in_tag {
            in_tag = false;
            continue;
        }
        if !in_tag {
            out.push(c);
        }
    }
    out
}

fn run_len(b: &[u8], i: usize) -> usize {
    let ch = b[i];
    let mut n = 0;
    while i + n < b.len() && b[i + n] == ch {
        n += 1;
    }
    n
}

struct Parsed {
    end: usize,
    image: bool,
    text: String,
    body: Body,
}

enum Body {
    Dest(String),
    Ref(String),
}

fn parse_md_link(b: &[u8], i: usize, _line: u32) -> Option<Parsed> {
    let mut p = i;
    let image = if b[p] == b'!' {
        if p + 1 >= b.len() || b[p + 1] != b'[' {
            return None;
        }
        p += 1;
        true
    } else {
        false
    };
    if b.get(p) != Some(&b'[') {
        return None;
    }
    // Escaped bracket.
    if p > 0 && b[p - 1] == b'\\' && !image {
        return None;
    }
    let (text, after_label) = read_label(b, p)?;
    if after_label >= b.len() {
        return None;
    }
    if b[after_label] == b'(' {
        let (dest, end) = read_inline_dest(b, after_label)?;
        return Some(Parsed {
            end,
            image,
            text,
            body: Body::Dest(dest),
        });
    }
    if b[after_label] == b'[' {
        let (id, end) = read_label(b, after_label)?;
        let id = if id.is_empty() { text.clone() } else { id };
        return Some(Parsed {
            end,
            image,
            text,
            body: Body::Ref(id),
        });
    }
    // Shortcut reference `[label]`. It becomes a link only when a
    // definition for that label exists. Otherwise it is ordinary prose.
    Some(Parsed {
        end: after_label,
        image,
        text: text.clone(),
        body: Body::Ref(text),
    })
}

fn read_label(b: &[u8], open: usize) -> Option<(String, usize)> {
    if b.get(open) != Some(&b'[') {
        return None;
    }
    let mut k = open + 1;
    let mut depth = 1;
    let start = k;
    let limit = (open + 1000).min(b.len());
    while k < limit {
        if b[k] == b'\\' {
            k += 2;
            continue;
        }
        if b[k] == b'[' {
            depth += 1;
        } else if b[k] == b']' {
            depth -= 1;
            if depth == 0 {
                let text = String::from_utf8_lossy(&b[start..k]).into_owned();
                return Some((text, k + 1));
            }
        }
        k += 1;
    }
    None
}

fn read_inline_dest(b: &[u8], open_paren: usize) -> Option<(String, usize)> {
    let mut k = open_paren + 1;
    k = skip_ws(b, k);
    if k >= b.len() {
        return None;
    }
    let dest = if b[k] == b'<' {
        let s = k + 1;
        k += 1;
        while k < b.len() && b[k] != b'>' && b[k] != b'\n' {
            k += 1;
        }
        if k >= b.len() || b[k] != b'>' {
            return None;
        }
        let d = String::from_utf8_lossy(&b[s..k]).trim().to_string();
        k += 1;
        d
    } else {
        let s = k;
        let mut depth = 1; // we are inside the opening paren; count extra
        // Destination ends at whitespace. Nested parens are included.
        while k < b.len() && b[k] != b'\n' {
            if b[k] == b'\\' {
                k += 2;
                continue;
            }
            if b[k] == b'(' {
                depth += 1;
            } else if b[k] == b')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            } else if b[k] == b' ' || b[k] == b'\t' {
                if depth == 1 {
                    break;
                }
            }
            k += 1;
        }
        String::from_utf8_lossy(&b[s..k]).trim().to_string()
    };
    k = skip_ws(b, k);
    if k < b.len() && (b[k] == b'"' || b[k] == b'\'') {
        let q = b[k];
        k += 1;
        while k < b.len() && b[k] != q && b[k] != b'\n' {
            k += 1;
        }
        if k >= b.len() || b[k] != q {
            return None;
        }
        k += 1;
        k = skip_ws(b, k);
    }
    if k >= b.len() || b[k] != b')' {
        return None;
    }
    Some((dest, k + 1))
}

fn skip_ws(b: &[u8], mut k: usize) -> usize {
    while k < b.len() && (b[k] == b' ' || b[k] == b'\t') {
        k += 1;
    }
    k
}

fn comment_at(b: &[u8], i: usize) -> bool {
    b.len() >= i + 4 && &b[i..i + 4] == b"<!--"
}

fn skip_comment(b: &[u8], i: usize, line: &mut u32) -> usize {
    let mut k = i + 4;
    while k + 2 < b.len() {
        if b[k] == b'\n' {
            *line += 1;
        }
        if &b[k..k + 3] == b"-->" {
            return k + 3;
        }
        k += 1;
    }
    b.len()
}

fn script_or_style_at(b: &[u8], i: usize) -> bool {
    let rest = &b[i..];
    starts_tag(rest, b"script") || starts_tag(rest, b"style")
}

fn starts_tag(rest: &[u8], name: &[u8]) -> bool {
    if rest.len() < name.len() + 1 || rest[0] != b'<' {
        return false;
    }
    let got = &rest[1..1 + name.len()];
    if !got.eq_ignore_ascii_case(name) {
        return false;
    }
    let n = 1 + name.len();
    rest.len() == n || matches!(rest[n], b' ' | b'\t' | b'\n' | b'\r' | b'>' | b'/')
}

fn skip_script_or_style(b: &[u8], i: usize, line: &mut u32) -> usize {
    let name: &[u8] = if starts_tag(&b[i..], b"script") {
        b"script"
    } else {
        b"style"
    };
    let mut k = i + 1;
    while k < b.len() && b[k] != b'>' {
        if b[k] == b'\n' {
            *line += 1;
        }
        k += 1;
    }
    if k < b.len() {
        k += 1;
    }
    let close = format!("</{}>", String::from_utf8_lossy(name));
    let cb = close.as_bytes();
    while k + cb.len() <= b.len() {
        if b[k] == b'\n' {
            *line += 1;
        }
        if b[k..k + cb.len()].eq_ignore_ascii_case(cb) {
            return k + cb.len();
        }
        k += 1;
    }
    b.len()
}

fn skip_code_span(b: &[u8], i: usize, line: &mut u32) -> usize {
    let n = run_len(b, i);
    let mut k = i + n;
    while k < b.len() {
        if b[k] == b'\n' {
            *line += 1;
        }
        if b[k] == b'`' {
            let m = run_len(b, k);
            if m == n {
                return k + m;
            }
            k += m;
            continue;
        }
        k += 1;
    }
    // Unclosed: do not swallow the rest of the file.
    i + n
}

fn html_url_attr(b: &[u8], i: usize) -> Option<(usize, String)> {
    if b.get(i) != Some(&b'<') {
        return None;
    }
    let mut k = i + 1;
    while k < b.len() && b[k] != b'>' && b[k] != b'\n' {
        k += 1;
    }
    if k >= b.len() || b[k] != b'>' {
        return None;
    }
    let tag = &b[i + 1..k];
    let dest = attr_value(tag, b"href").or_else(|| attr_value(tag, b"src"))?;
    Some((k + 1, dest))
}

fn html_id_at(b: &[u8], i: usize) -> Option<String> {
    if b.get(i) != Some(&b'<') {
        return None;
    }
    let mut k = i + 1;
    while k < b.len() && b[k] != b'>' && !(b[k] == b'\n' && k > i + 500) {
        k += 1;
    }
    if k >= b.len() || b[k] != b'>' {
        return None;
    }
    let tag = &b[i + 1..k];
    attr_value(tag, b"id").or_else(|| attr_value(tag, b"name"))
}

fn attr_value(tag: &[u8], name: &[u8]) -> Option<String> {
    let lower: Vec<u8> = tag.iter().map(|c| c.to_ascii_lowercase()).collect();
    let mut search_from = 0;
    while search_from + name.len() < lower.len() {
        if let Some(pos) = find_sub(&lower[search_from..], name) {
            let abs = search_from + pos;
            let before_ok = abs == 0 || !lower[abs - 1].is_ascii_alphanumeric();
            let after = abs + name.len();
            if before_ok && after < lower.len() && (lower[after] == b'=' || lower[after].is_ascii_whitespace())
            {
                let mut v = after;
                while v < tag.len() && tag[v].is_ascii_whitespace() {
                    v += 1;
                }
                if v >= tag.len() || tag[v] != b'=' {
                    search_from = abs + 1;
                    continue;
                }
                v += 1;
                while v < tag.len() && tag[v].is_ascii_whitespace() {
                    v += 1;
                }
                if v >= tag.len() {
                    return None;
                }
                if tag[v] == b'"' || tag[v] == b'\'' {
                    let q = tag[v];
                    v += 1;
                    let s = v;
                    while v < tag.len() && tag[v] != q {
                        v += 1;
                    }
                    return Some(decode_entities(&String::from_utf8_lossy(&tag[s..v])));
                }
                let s = v;
                while v < tag.len() && !tag[v].is_ascii_whitespace() && tag[v] != b'>' {
                    v += 1;
                }
                return Some(decode_entities(&String::from_utf8_lossy(&tag[s..v])));
            }
            search_from = abs + 1;
        } else {
            break;
        }
    }
    None
}

fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn dest_is_probably_image(dest: &str) -> bool {
    let d = dest.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp"]
        .iter()
        .any(|e| d.contains(e))
}

pub fn write_reports(report: &Report, out_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(out_dir)?;
    let summary = render_summary(report);
    fs::write(out_dir.join("phase1-summary.txt"), &summary)?;
    fs::write(out_dir.join("phase1-problems.txt"), render_problems(report))?;
    fs::write(out_dir.join("phase1-problems.jsonl"), render_jsonl(report))?;
    fs::write(
        out_dir.join("phase1-duplicate-anchors.txt"),
        render_dups(report),
    )?;
    Ok(())
}

pub fn render_summary(report: &Report) -> String {
    let mut counts: BTreeMap<Class, usize> = BTreeMap::new();
    for p in &report.problems {
        *counts.entry(p.class).or_insert(0) += 1;
    }
    let mut notes: BTreeMap<Class, usize> = BTreeMap::new();
    for n in &report.notes {
        *notes.entry(n.class).or_insert(0) += 1;
    }
    let mut s = String::new();
    s.push_str("Link check\n");
    s.push_str(&format!(
        "files: {} markdown, {} html\n",
        report.files_md, report.files_html
    ));
    s.push_str(&format!("links checked: {}\n", report.links_checked));
    s.push_str(&format!("external skipped: {}\n", report.external_skipped));
    s.push_str(&format!("problems: {}\n", report.problems.len()));
    for (c, n) in &counts {
        s.push_str(&format!("  {}: {n}\n", c.as_str()));
    }
    s.push_str(&format!("notes: {}\n", report.notes.len()));
    for (c, n) in &notes {
        s.push_str(&format!("  {}: {n}\n", c.as_str()));
    }
    s.push_str(&format!(
        "duplicate heading anchors: {}\n",
        report.duplicates.len()
    ));
    if !report.read_errors.is_empty() {
        s.push_str(&format!("read errors: {}\n", report.read_errors.len()));
        for e in &report.read_errors {
            s.push_str(&format!("  {e}\n"));
        }
    }
    s
}

fn render_problems(report: &Report) -> String {
    let mut s = String::new();
    s.push_str(&render_summary(report));
    s.push('\n');
    let mut current: Option<Class> = None;
    for p in &report.problems {
        if current != Some(p.class) {
            current = Some(p.class);
            s.push_str(&format!("\n## {}\n", p.class.as_str()));
        }
        s.push_str(&format!(
            "{}:{}  {}  {}  -> {}  ({})\n",
            p.path,
            p.line,
            p.kind.as_str(),
            p.target,
            p.resolved,
            p.detail
        ));
    }
    s
}

fn render_jsonl(report: &Report) -> String {
    let mut s = String::new();
    for p in report.problems.iter().chain(report.notes.iter()) {
        s.push_str(&format!(
            "{{\"path\":{},\"line\":{},\"class\":{},\"kind\":{},\"target\":{},\"resolved\":{},\"detail\":{}}}\n",
            json_str(&p.path),
            p.line,
            json_str(p.class.as_str()),
            json_str(p.kind.as_str()),
            json_str(&p.target),
            json_str(&p.resolved),
            json_str(&p.detail)
        ));
    }
    s
}

fn render_dups(report: &Report) -> String {
    let mut s = String::new();
    s.push_str(&format!("duplicate heading anchors: {}\n", report.duplicates.len()));
    for d in &report.duplicates {
        s.push_str(&format!(
            "{}:{}  {} -> {}\n",
            d.path, d.line, d.base, d.assigned
        ));
    }
    s
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_matches_github_on_lesson_headings() {
        assert_eq!(
            slug("Windows quoted check commands"),
            "windows-quoted-check-commands"
        );
        assert_eq!(
            slug("A lab's pick must be backed by tests that measure the property it relies on"),
            "a-labs-pick-must-be-backed-by-tests-that-measure-the-property-it-relies-on"
        );
        assert_eq!(slug("First labs, 23 Nov 2026"), "first-labs-23-nov-2026");
    }

    #[test]
    fn duplicate_headings_get_a_suffix() {
        let (links, anchors) = scan_markdown(
            "t.md",
            "# Foo\n\n# Foo\n\n# Foo\n",
        );
        assert!(links.is_empty());
        assert!(anchors.ids.contains("foo"));
        assert!(anchors.ids.contains("foo-1"));
        assert!(anchors.ids.contains("foo-2"));
    }

    #[test]
    fn skips_fences_comments_and_inline_code() {
        let dir = temp_tree("skip");
        fs::write(
            dir.join("a.md"),
            "```\n[nope](missing.md)\n```\n\n`[nope](missing.md)`\n\n<!-- [nope](missing.md) -->\n\n[yes](there.md)\n",
        )
        .unwrap();
        fs::write(dir.join("there.md"), "# There\n").unwrap();
        let report = check_root(&dir);
        assert_eq!(report.problems.len(), 0, "{:?}", report.problems);
        assert_eq!(report.links_checked, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_and_missing_anchor() {
        let dir = temp_tree("miss");
        fs::write(
            dir.join("a.md"),
            "# Top\n\n[gone](nope.md)\n\n[bad](b.md#not-a-heading)\n\n[ok](b.md#real-one)\n\n[out](https://example.com/x)\n\n[addr](90.50.10.0424)\n",
        )
        .unwrap();
        fs::write(dir.join("b.md"), "# Real one\n").unwrap();
        let report = check_root(&dir);
        let classes: Vec<_> = report.problems.iter().map(|p| p.class).collect();
        assert!(classes.contains(&Class::MissingFile), "{:?}", report.problems);
        assert!(classes.contains(&Class::MissingAnchor), "{:?}", report.problems);
        assert!(!classes.contains(&Class::SeqAddress));
        assert!(report.notes.iter().any(|n| n.class == Class::SeqAddress));
        assert_eq!(report.external_skipped, 1);
        assert!(report.problems.iter().all(|p| p.target != "https://example.com/x"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn anchor_on_same_file_and_case() {
        let dir = temp_tree("anchor");
        fs::write(
            dir.join("a.md"),
            "# Hello There\n\n[good](#hello-there)\n\n[capped](#Hello-There)\n",
        )
        .unwrap();
        let report = check_root(&dir);
        assert!(
            report.problems.iter().any(|p| p.class == Class::AnchorCase),
            "{:?}",
            report.problems
        );
        assert!(!report.problems.iter().any(|p| p.class == Class::MissingAnchor));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parent_link_image_html_and_directory() {
        let dir = temp_tree("rel");
        fs::create_dir(dir.join("sub")).unwrap();
        fs::write(dir.join("root.md"), "# R\n").unwrap();
        fs::write(
            dir.join("sub/a.md"),
            "[up](../root.md)\n\n![pic](../nope.png)\n\nSee <a href=\"../root.md\">x</a>\n\n[dir](../sub)\n",
        )
        .unwrap();
        let report = check_root(&dir);
        assert!(
            report.problems.iter().any(|p| p.class == Class::MissingFile && p.kind == LinkKind::Image),
            "{:?}",
            report.problems
        );
        assert!(report.problems.iter().any(|p| p.class == Class::IsDirectory));
        // The two good links must not be problems.
        assert_eq!(
            report.problems.iter().filter(|p| p.class == Class::MissingFile).count(),
            1
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reference_definition_is_checked_and_bare_brackets_are_not() {
        let dir = temp_tree("ref");
        fs::write(
            dir.join("a.md"),
            "[S1][S5]\n\n[the page][home]\n\n[home]: there.md\n",
        )
        .unwrap();
        fs::write(dir.join("there.md"), "# T\n").unwrap();
        let report = check_root(&dir);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        assert_eq!(report.links_checked, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn escapes_repo() {
        let dir = temp_tree("esc");
        fs::write(dir.join("a.md"), "[out](../../../../etc/passwd)\n").unwrap();
        let report = check_root(&dir);
        assert!(
            report.problems.iter().any(|p| p.class == Class::EscapesRepo),
            "{:?}",
            report.problems
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn percent_encoded_space_resolves() {
        let dir = temp_tree("pct");
        fs::write(dir.join("my file.md"), "# M\n").unwrap();
        fs::write(dir.join("a.md"), "[m](my%20file.md)\n").unwrap();
        let report = check_root(&dir);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn seq_shape() {
        assert!(looks_like_seq("90.50.10.0424"));
        assert!(looks_like_seq("05.01"));
        assert!(looks_like_seq("00.00.00.0055.brands.06.01.draft"));
        assert!(!looks_like_seq("README.md"));
        assert!(!looks_like_seq("../nope.md"));
        assert!(!looks_like_seq("old.12"));
    }

    #[test]
    fn custom_heading_id_counts() {
        let dir = temp_tree("custom");
        fs::write(dir.join("a.md"), "# Title {#kept-id}\n\n[a](#kept-id)\n").unwrap();
        let report = check_root(&dir);
        assert!(report.problems.is_empty(), "{:?}", report.problems);
        let _ = fs::remove_dir_all(&dir);
    }

    fn temp_tree(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "doc-link-check-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }
}
