//! Inline Moodle Page reader and direct Classroom file downloads.
use super::classroom::{UNAVAILABLE, WEB_PAGE, moved_to};
use super::{AuthResult, Connection, Context, read_body_with_limit, selector};
use reqwest::{
    Response,
    header::{CONTENT_DISPOSITION, CONTENT_TYPE},
};
use scraper::{ElementRef, Html, Node};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::Url;

const PAGE_LIMIT: usize = 2 * 1024 * 1024;
const DOWNLOAD_LIMIT: usize = 50 * 1024 * 1024;
const MAX_HTML_DEPTH: usize = 64;
/// A file's own page in Classroom, and where Moodle serves files from.
const RESOURCE_PAGE: &str = "/mod/resource/view.php";
const FILES: &str = "/pluginfile.php/";

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialPageContent {
    pub title: String,
    pub modified: Option<String>,
    pub blocks: Vec<PageBlock>,
    pub url: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PageBlock {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        runs: Vec<TextRun>,
    },
    List {
        ordered: bool,
        items: Vec<Vec<TextRun>>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Code {
        text: String,
    },
    Quote {
        text: String,
    },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextRun {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub strong: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub italic: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub code: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub br: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedMaterial {
    pub path: String,
    pub filename: String,
    pub bytes: u64,
}

impl Connection {
    /// Fetches a Classroom Moodle `Page` (`/mod/page/view.php?id=...`) and
    /// extracts clean, structured text blocks with safe links.
    pub(in crate::auth) async fn classroom_material_page(
        &self,
        raw_url: &str,
        context: &Context,
    ) -> AuthResult<MaterialPageContent> {
        let id = validated_module_id(raw_url, &self.origin, "/mod/page/view.php")
            .ok_or("Invalid Classroom page link.")?;
        let url = self.url(&format!("/mod/page/view.php?id={id}"));
        let response = self
            .request(
                self.client
                    .get(url.clone())
                    .header("Referer", self.url("/my/").as_str()),
                context,
            )
            .await?;
        if moved_to(&response, &url)?.is_some() {
            return Err(UNAVAILABLE.into());
        }
        if !response.status().is_success() {
            return Err("Classroom could not open this page. Please try again.".into());
        }
        let body = read_body_with_limit(response, context, PAGE_LIMIT).await?;
        Ok(extract_material_page(&body, &self.origin, url.as_str()))
    }

    /// Downloads a Classroom Moodle `Resource` (`/mod/resource/view.php?id=...`)
    /// into `download_dir`, following only same-origin Classroom redirects.
    /// How long it may take is up to `context` (`Context::for_download`).
    pub(in crate::auth) async fn classroom_download_material(
        &self,
        raw_url: &str,
        suggested_name: Option<&str>,
        download_dir: &Path,
        context: &Context,
    ) -> AuthResult<DownloadedMaterial> {
        let id = validated_module_id(raw_url, &self.origin, RESOURCE_PAGE)
            .ok_or("Invalid Classroom file link.")?;
        let page = self.url(&format!("{RESOURCE_PAGE}?id={id}&redirect=1"));
        let mut response = self.follow_same_origin(page, context).await?;

        // Some Moodle resources render an intermediate HTML page linking to
        // pluginfile.php. Any other page, such as the course, links files
        // that are not this one.
        if is_html(&content_type(&response)) && response.url().path() == RESOURCE_PAGE {
            let html = read_body_with_limit(response, context, PAGE_LIMIT).await?;
            let file_url = resource_file_url(&html, &self.origin)
                .ok_or("This material cannot be downloaded directly. Open it in Classroom.")?;
            response = self.follow_same_origin(file_url, context).await?;
        }

        let final_url = response.url().clone();
        let final_ct = content_type(&response);
        if is_html(&final_ct) {
            return Err(not_a_file(final_url.path()).into());
        }
        if response
            .content_length()
            .is_some_and(|len| len > DOWNLOAD_LIMIT as u64)
        {
            return Err("File is larger than the 50 MB direct download limit.".into());
        }

        let disposition = response
            .headers()
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .and_then(content_disposition_filename);
        let url_name = final_url
            .path_segments()
            .and_then(|mut s| s.next_back())
            .map(percent_decode_lossy)
            .filter(|name| !name.is_empty() && name != "view.php");
        let raw_name = disposition
            .or(url_name)
            .or_else(|| suggested_name.map(str::to_owned))
            .unwrap_or_else(|| format!("classroom-file-{id}"));
        let filename = ensure_extension(&safe_filename(&raw_name), &final_ct);

        std::fs::create_dir_all(download_dir)
            .map_err(|_| "Could not access the Downloads folder.")?;
        let mut tmp = tempfile::Builder::new()
            .prefix(".miadl-")
            .suffix(".tmp")
            .tempfile_in(download_dir)
            .map_err(|_| "Could not create the file in Downloads.")?;
        let mut total: u64 = 0;
        let write_result: AuthResult<()> = async {
            use std::io::Write;
            while let Some(chunk) = context.wait(response.chunk()).await? {
                total += chunk.len() as u64;
                if total > DOWNLOAD_LIMIT as u64 {
                    return Err("File is larger than the 50 MB direct download limit.".into());
                }
                tmp.as_file_mut()
                    .write_all(&chunk)
                    .map_err(|_| "Could not save the downloaded file.")?;
            }
            tmp.as_file_mut()
                .flush()
                .map_err(|_| "Could not finish saving the downloaded file.")?;
            Ok(())
        }
        .await;

        write_result?;
        let dest = persist_unique(tmp, download_dir, &filename)?;
        let saved_name = dest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&filename)
            .to_owned();
        Ok(DownloadedMaterial {
            path: dest.to_string_lossy().into_owned(),
            filename: saved_name,
            bytes: total,
        })
    }

    async fn follow_same_origin(&self, mut url: Url, context: &Context) -> AuthResult<Response> {
        for _ in 0..5 {
            let response = self
                .request(
                    self.client
                        .get(url.clone())
                        .header("Referer", self.url("/my/").as_str())
                        // The client's own limit covers the body too, which is
                        // too short for a large file.
                        .timeout(context.time_left()),
                    context,
                )
                .await?;
            if let Some(next) = moved_to(&response, &url)? {
                url = next;
                continue;
            }
            if !response.status().is_success() {
                return Err("Classroom could not download this file. Please try again.".into());
            }
            return Ok(response);
        }
        Err("Classroom redirected too many times.".into())
    }
}

fn validated_module_id(raw_url: &str, origin: &Url, expected_path: &str) -> Option<u64> {
    let url = Url::parse(raw_url).ok()?;
    if url.origin() != origin.origin() || url.path() != expected_path {
        return None;
    }
    url.query_pairs()
        .find(|(k, _)| k == "id")?
        .1
        .parse::<u64>()
        .ok()
        .filter(|id| *id > 0)
}

fn content_type(response: &Response) -> String {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned()
}

fn is_html(content_type: &str) -> bool {
    content_type.to_ascii_lowercase().contains("text/html")
}

/// What to tell the student when a download ends on a web page: the file is
/// one itself, or Classroom sent them elsewhere because it is gone.
fn not_a_file(path: &str) -> &'static str {
    if path == RESOURCE_PAGE || path.starts_with(FILES) {
        WEB_PAGE
    } else {
        UNAVAILABLE
    }
}

fn resource_file_url(html: &str, origin: &Url) -> Option<Url> {
    let doc = Html::parse_document(html);
    for link in doc.select(selector("a[href*='pluginfile.php']")) {
        let Some(href) = link.value().attr("href") else {
            continue;
        };
        let Ok(url) = origin.join(href) else {
            continue;
        };
        if url.origin() == origin.origin() && url.path().contains(FILES) {
            return Some(url);
        }
    }
    None
}

fn extract_material_page(body: &str, origin: &Url, page_url: &str) -> MaterialPageContent {
    let doc = Html::parse_document(body);
    let title = doc
        .select(selector(
            "#page-header h1, #region-main h1, #region-main h2",
        ))
        .map(|el| collapse_ws(&el.text().collect::<String>()))
        .find(|t| !t.is_empty())
        .or_else(|| {
            doc.select(selector("title"))
                .next()
                .map(|el| collapse_ws(&el.text().collect::<String>()))
                .filter(|t| !t.is_empty())
        })
        .unwrap_or_else(|| "Page".into());

    let modified = doc
        .select(selector("#region-main .modified, .modified"))
        .map(|el| collapse_ws(&el.text().collect::<String>()))
        .find(|t| !t.is_empty());

    let container = doc
        .select(selector(
            "#region-main [role='main'] .generalbox, #region-main .generalbox, [role='main'] .box",
        ))
        .next()
        .or_else(|| {
            doc.select(selector("#region-main [role='main'], #region-main"))
                .next()
        });

    let mut blocks = Vec::new();
    if let Some(root) = container {
        collect_blocks(root, origin, 0, &mut blocks);
    }
    MaterialPageContent {
        title,
        modified,
        blocks,
        url: page_url.to_owned(),
    }
}

fn collect_blocks(root: ElementRef<'_>, origin: &Url, depth: usize, blocks: &mut Vec<PageBlock>) {
    if depth >= MAX_HTML_DEPTH {
        return;
    }
    let mut inline_buf = Vec::new();
    let flush_inline = |buf: &mut Vec<TextRun>, blocks: &mut Vec<PageBlock>| {
        let runs = normalize_runs(std::mem::take(buf));
        if !runs.is_empty() {
            blocks.push(PageBlock::Paragraph { runs });
        }
    };

    for child in root.children() {
        match child.value() {
            Node::Text(text) => {
                let s = text.text.as_ref();
                if !s.trim().is_empty() || !inline_buf.is_empty() {
                    inline_buf.push(TextRun {
                        text: s.to_owned(),
                        href: None,
                        strong: false,
                        italic: false,
                        code: false,
                        br: false,
                    });
                }
            }
            Node::Element(el) => {
                let Some(el_ref) = ElementRef::wrap(child) else {
                    continue;
                };
                let tag = el.name();
                if matches!(
                    tag,
                    "script" | "style" | "noscript" | "nav" | "button" | "form"
                ) {
                    continue;
                }
                if el
                    .attr("class")
                    .is_some_and(|c| c.contains("modified") || c.contains("activity-navigation"))
                {
                    continue;
                }
                match tag {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        flush_inline(&mut inline_buf, blocks);
                        let level = tag.as_bytes()[1].saturating_sub(b'0').clamp(1, 6);
                        let text = collapse_ws(&el_ref.text().collect::<String>());
                        if !text.is_empty() {
                            blocks.push(PageBlock::Heading { level, text });
                        }
                    }
                    "p" => {
                        flush_inline(&mut inline_buf, blocks);
                        let mut runs = Vec::new();
                        collect_inline(el_ref, origin, None, false, false, false, 0, &mut runs);
                        push_paragraphs_from_runs(runs, blocks);
                    }
                    "ul" | "ol" => {
                        flush_inline(&mut inline_buf, blocks);
                        let ordered = tag == "ol";
                        let mut items = Vec::new();
                        for li in el_ref.children().filter_map(ElementRef::wrap) {
                            if li.value().name() != "li" {
                                continue;
                            }
                            let mut runs = Vec::new();
                            collect_inline(li, origin, None, false, false, false, 0, &mut runs);
                            let runs = normalize_runs(runs);
                            if !runs.is_empty() {
                                items.push(runs);
                            }
                        }
                        if !items.is_empty() {
                            blocks.push(PageBlock::List { ordered, items });
                        }
                    }
                    "pre" => {
                        flush_inline(&mut inline_buf, blocks);
                        let text = el_ref.text().collect::<String>();
                        let trimmed = text.trim_matches('\n');
                        if !trimmed.trim().is_empty() {
                            blocks.push(PageBlock::Code {
                                text: trimmed.to_owned(),
                            });
                        }
                    }
                    "blockquote" => {
                        flush_inline(&mut inline_buf, blocks);
                        let text = collapse_ws(&el_ref.text().collect::<String>());
                        if !text.is_empty() {
                            blocks.push(PageBlock::Quote { text });
                        }
                    }
                    "table" => {
                        flush_inline(&mut inline_buf, blocks);
                        let mut headers = Vec::new();
                        let mut rows = Vec::new();
                        for tr in el_ref.select(selector("tr")) {
                            let ths: Vec<String> = tr
                                .select(selector("th"))
                                .map(|c| collapse_ws(&c.text().collect::<String>()))
                                .collect();
                            let tds: Vec<String> = tr
                                .select(selector("td"))
                                .map(|c| collapse_ws(&c.text().collect::<String>()))
                                .collect();
                            if headers.is_empty() && !ths.is_empty() && tds.is_empty() {
                                headers = ths;
                            } else {
                                let cells: Vec<String> = tr
                                    .select(selector("th, td"))
                                    .map(|c| collapse_ws(&c.text().collect::<String>()))
                                    .collect();
                                if cells.iter().any(|c| !c.is_empty()) {
                                    rows.push(cells);
                                }
                            }
                        }
                        if !headers.is_empty() || !rows.is_empty() {
                            blocks.push(PageBlock::Table { headers, rows });
                        }
                    }
                    "div" | "section" | "article" | "main" => {
                        flush_inline(&mut inline_buf, blocks);
                        collect_blocks(el_ref, origin, depth + 1, blocks);
                    }
                    "br" => {
                        inline_buf.push(TextRun {
                            text: String::new(),
                            href: None,
                            strong: false,
                            italic: false,
                            code: false,
                            br: true,
                        });
                    }
                    _ => {
                        collect_inline(
                            el_ref,
                            origin,
                            None,
                            false,
                            false,
                            false,
                            0,
                            &mut inline_buf,
                        );
                    }
                }
            }
            _ => {}
        }
    }
    if !inline_buf.is_empty() {
        push_paragraphs_from_runs(inline_buf, blocks);
    }
}

fn push_paragraphs_from_runs(runs: Vec<TextRun>, blocks: &mut Vec<PageBlock>) {
    let mut current: Vec<TextRun> = Vec::new();
    let mut br_streak = 0usize;
    for run in runs {
        if run.br {
            br_streak += 1;
            if br_streak >= 2 {
                let norm = normalize_runs(std::mem::take(&mut current));
                if !norm.is_empty() {
                    blocks.push(PageBlock::Paragraph { runs: norm });
                }
            }
            continue;
        }
        if br_streak == 1 && !current.is_empty() {
            current.push(TextRun {
                text: String::new(),
                href: None,
                strong: false,
                italic: false,
                code: false,
                br: true,
            });
        }
        br_streak = 0;
        current.push(run);
    }
    let norm = normalize_runs(current);
    if !norm.is_empty() {
        blocks.push(PageBlock::Paragraph { runs: norm });
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_inline(
    el: ElementRef<'_>,
    origin: &Url,
    href: Option<&str>,
    strong: bool,
    italic: bool,
    code: bool,
    depth: usize,
    out: &mut Vec<TextRun>,
) {
    if depth >= MAX_HTML_DEPTH {
        return;
    }
    let tag = el.value().name();
    if matches!(tag, "script" | "style" | "noscript") {
        return;
    }
    let next_href: Option<String> = if tag == "a" {
        el.value()
            .attr("href")
            .and_then(|raw| safe_href(raw, origin))
            .or_else(|| href.map(str::to_owned))
    } else {
        href.map(str::to_owned)
    };
    let next_strong = strong || matches!(tag, "strong" | "b");
    let next_italic = italic || matches!(tag, "em" | "i");
    let next_code = code || tag == "code";

    for child in el.children() {
        match child.value() {
            Node::Text(t) => {
                out.push(TextRun {
                    text: t.text.as_ref().to_owned(),
                    href: next_href.clone(),
                    strong: next_strong,
                    italic: next_italic,
                    code: next_code,
                    br: false,
                });
            }
            Node::Element(child_el) => {
                if child_el.name() == "br" {
                    out.push(TextRun {
                        text: String::new(),
                        href: None,
                        strong: false,
                        italic: false,
                        code: false,
                        br: true,
                    });
                } else if let Some(child_ref) = ElementRef::wrap(child) {
                    collect_inline(
                        child_ref,
                        origin,
                        next_href.as_deref(),
                        next_strong,
                        next_italic,
                        next_code,
                        depth + 1,
                        out,
                    );
                }
            }
            _ => {}
        }
    }
}

fn safe_href(raw: &str, origin: &Url) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let url = origin.join(trimmed).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.to_string())
}

fn normalize_runs(raw: Vec<TextRun>) -> Vec<TextRun> {
    let mut out: Vec<TextRun> = Vec::new();
    for mut run in raw {
        if run.br {
            if let Some(prev) = out.last_mut()
                && !prev.br
            {
                prev.text = prev.text.trim_end().to_owned();
                if !prev.text.is_empty() {
                    out.push(run);
                }
            }
            continue;
        }
        let had_leading = run.text.chars().next().is_some_and(char::is_whitespace);
        let had_trailing = run.text.chars().last().is_some_and(char::is_whitespace);
        let collapsed = collapse_ws(&run.text);
        if collapsed.is_empty() {
            if let Some(prev) = out.last_mut()
                && !prev.br
                && !prev.text.ends_with(' ')
            {
                prev.text.push(' ');
            }
            continue;
        }
        let mut text = String::new();
        if had_leading
            && let Some(prev) = out.last()
            && !prev.br
            && !prev.text.ends_with(' ')
        {
            text.push(' ');
        }
        text.push_str(&collapsed);
        if had_trailing {
            text.push(' ');
        }
        run.text = text;
        if let Some(prev) = out.last_mut()
            && !prev.br
            && prev.href == run.href
            && prev.strong == run.strong
            && prev.italic == run.italic
            && prev.code == run.code
        {
            prev.text.push_str(&run.text);
            continue;
        }
        out.push(run);
    }
    while out.first().is_some_and(|r| r.br) {
        out.remove(0);
    }
    while out.last().is_some_and(|r| r.br) {
        out.pop();
    }
    if let Some(first) = out.first_mut() {
        first.text = first.text.trim_start().to_owned();
    }
    if let Some(last) = out.last_mut() {
        last.text = last.text.trim_end().to_owned();
    }
    out.retain(|r| r.br || !r.text.is_empty());
    out
}

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn content_disposition_filename(header: &str) -> Option<String> {
    // Prefer RFC 5987 filename*=UTF-8''... over plain filename="..."
    for part in header.split(';').map(str::trim) {
        if let Some(rest) = part
            .strip_prefix("filename*=")
            .or_else(|| part.strip_prefix("FILENAME*="))
        {
            let value = rest.trim_matches('"');
            let encoded = value.split("''").nth(1).unwrap_or(value);
            let decoded = percent_decode_lossy(encoded);
            if !decoded.trim().is_empty() {
                return Some(decoded);
            }
        }
    }
    for part in header.split(';').map(str::trim) {
        if let Some(rest) = part
            .strip_prefix("filename=")
            .or_else(|| part.strip_prefix("FILENAME="))
        {
            let value = rest.trim_matches('"').trim();
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    None
}

fn percent_decode_lossy(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn is_bidi_or_format(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

fn is_windows_reserved_stem(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn safe_filename(raw: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let cleaned: String = leaf
        .chars()
        .filter(|&c| !is_bidi_or_format(c))
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    let clipped: String = trimmed.chars().take(140).collect();
    if clipped.is_empty() {
        "material".into()
    } else if is_windows_reserved_stem(&clipped) {
        format!("_{clipped}")
    } else {
        clipped
    }
}

fn ensure_extension(filename: &str, content_type: &str) -> String {
    if Path::new(filename).extension().is_some() {
        return filename.to_owned();
    }
    let ct = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let ext = match ct.as_str() {
        "application/pdf" => Some("pdf"),
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => Some("pptx"),
        "application/vnd.ms-powerpoint" => Some("ppt"),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => Some("docx"),
        "application/msword" => Some("doc"),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Some("xlsx"),
        "application/zip" => Some("zip"),
        "text/plain" => Some("txt"),
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        _ => None,
    };
    match ext {
        Some(ext) => format!("{filename}.{ext}"),
        None => filename.to_owned(),
    }
}

fn persist_unique(
    mut tmp: tempfile::NamedTempFile,
    dir: &Path,
    filename: &str,
) -> AuthResult<PathBuf> {
    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("material");
    let ext = path.extension().and_then(|e| e.to_str());

    for n in 0..1000u32 {
        let candidate = if n == 0 {
            dir.join(filename)
        } else {
            match ext {
                Some(ext) => dir.join(format!("{stem} ({n}).{ext}")),
                None => dir.join(format!("{stem} ({n})")),
            }
        };
        match tmp.persist_noclobber(&candidate) {
            Ok(_) => return Ok(candidate),
            Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => {
                tmp = err.file;
            }
            Err(_) => return Err("Could not move the downloaded file into Downloads.".into()),
        }
    }
    Err("Too many copies of this file already exist in Downloads.".into())
}

#[cfg(test)]
mod tests {
    use super::super::{classroom::SESSION_EXPIRED, stand_in};
    use super::*;
    use std::{
        io::Write,
        net::TcpStream,
        sync::{Arc, Mutex},
        time::Duration,
    };
    use tokio_util::sync::CancellationToken;

    fn origin() -> Url {
        Url::parse("https://classroom.its.ac.id/").unwrap()
    }

    const SLIDES: &str = "https://classroom.its.ac.id/mod/resource/view.php?id=45";
    const FOUND_SLIDES: &str =
        "303 See Other\r\nLocation: /pluginfile.php/1/mod_resource/content/1/slides.pdf";

    /// Sends `size` bytes, four at a time with `pause` between them, and
    /// stops after `sent` of them.
    fn drip(stream: &mut TcpStream, kind: &str, size: usize, sent: usize, pause: Duration) {
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {size}\r\n\r\n"
        );
        for _ in 0..sent / 4 {
            let _ = stream.write_all(b"data");
            std::thread::sleep(pause);
        }
    }

    fn files_in(folder: &Path) -> Vec<String> {
        std::fs::read_dir(folder)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    #[tokio::test]
    async fn a_slow_download_takes_longer_than_other_requests_may() {
        let server = stand_in::serve(|path, _, stream| match path {
            "/mod/resource/view.php?id=45&redirect=1" => stand_in::reply(stream, FOUND_SLIDES, ""),
            "/pluginfile.php/1/mod_resource/content/1/slides.pdf" => {
                drip(stream, "application/pdf", 40, 40, Duration::from_millis(80));
            }
            _ => drip(stream, "text/html", 40, 40, Duration::from_millis(80)),
        });
        let connection = stand_in::classroom(server, Duration::from_millis(400));
        let context = Context::new(CancellationToken::new());
        let folder = tempfile::tempdir().unwrap();
        let saved = connection
            .classroom_download_material(SLIDES, None, folder.path(), &context.for_download())
            .await
            .unwrap();
        assert_eq!((saved.filename.as_str(), saved.bytes), ("slides.pdf", 40));
        assert_eq!(std::fs::read(&saved.path).unwrap(), b"data".repeat(10));
        // A page that drips as slowly still ends at the client's own limit.
        let page = "https://classroom.its.ac.id/mod/page/view.php?id=45";
        assert!(
            connection
                .classroom_material_page(page, &context)
                .await
                .is_err_and(|error| error == super::super::TIMED_OUT)
        );
    }

    #[tokio::test]
    async fn a_download_that_stops_coming_ends_and_leaves_no_file() {
        let server = stand_in::serve(|path, _, stream| {
            match path {
                "/mod/resource/view.php?id=45&redirect=1" => {
                    return stand_in::reply(stream, FOUND_SLIDES, "");
                }
                "/pluginfile.php/1/mod_resource/content/1/slides.pdf" => {
                    drip(stream, "application/pdf", 40, 8, Duration::ZERO);
                }
                // The other file gets no answer at all.
                _ => {}
            }
            std::thread::sleep(Duration::from_secs(30));
        });
        let connection = stand_in::classroom(server, Duration::from_secs(60));
        let folder = tempfile::tempdir().unwrap();
        let context = Context {
            stall: Some(Duration::from_millis(300)),
            ..Context::new(CancellationToken::new()).for_download()
        };
        for url in [
            SLIDES,
            "https://classroom.its.ac.id/mod/resource/view.php?id=46",
        ] {
            let download =
                connection.classroom_download_material(url, None, folder.path(), &context);
            let ended = tokio::time::timeout(Duration::from_secs(10), download)
                .await
                .expect("the download should end by itself");
            assert_eq!(ended.unwrap_err(), super::super::DOWNLOAD_TIMED_OUT);
            assert!(files_in(folder.path()).is_empty());
        }
    }

    #[tokio::test]
    async fn signing_out_stops_a_download() {
        let cancel = CancellationToken::new();
        let signed_out = cancel.clone();
        // The student signs out once the file has started to come in.
        let server = stand_in::serve(move |path, _, stream| {
            if path.starts_with(FILES) {
                drip(stream, "application/pdf", 40, 8, Duration::ZERO);
                signed_out.cancel();
                std::thread::sleep(Duration::from_secs(30));
            } else {
                stand_in::reply(stream, FOUND_SLIDES, "");
            }
        });
        let connection = stand_in::classroom(server, Duration::from_secs(60));
        let folder = tempfile::tempdir().unwrap();
        let context = Context::new(cancel).for_download();
        let download =
            connection.classroom_download_material(SLIDES, None, folder.path(), &context);
        let ended = tokio::time::timeout(Duration::from_secs(10), download)
            .await
            .expect("the download should end with the sign-in");
        assert_eq!(ended.unwrap_err(), "Connection cancelled.");
        assert!(files_in(folder.path()).is_empty());
    }

    #[tokio::test]
    async fn a_hidden_file_is_never_swapped_for_another_one() {
        let html = "200 OK\r\nContent-Type: text/html; charset=utf-8";
        let link = r#"<a href="/pluginfile.php/2/mod_resource/content/1/other.pdf">Other</a>"#;
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        let server = stand_in::serve(move |path, _, stream| {
            log.lock().unwrap().push(path.to_owned());
            match path {
                // Hidden: Moodle goes back to the course, which links others.
                "/mod/resource/view.php?id=45&redirect=1" | "/mod/page/view.php?id=45" => {
                    stand_in::reply(
                        stream,
                        "303 See Other\r\nLocation: /course/view.php?id=9",
                        "",
                    );
                }
                "/course/view.php?id=9" => stand_in::reply(stream, html, link),
                // A file with a page of its own, and one that is a page.
                "/mod/resource/view.php?id=46&redirect=1" => stand_in::reply(stream, html, link),
                "/mod/resource/view.php?id=47&redirect=1" => {
                    let head = "303 See Other\r\nLocation: /pluginfile.php/3/mod_resource/content/1/index.html";
                    stand_in::reply(stream, head, "");
                }
                "/pluginfile.php/3/mod_resource/content/1/index.html" => {
                    stand_in::reply(stream, html, link);
                }
                _ => stand_in::reply(stream, "200 OK\r\nContent-Type: application/pdf", "data"),
            }
        });
        let connection = stand_in::classroom(server, Duration::from_secs(20));
        let folder = tempfile::tempdir().unwrap();
        let context = Context::new(CancellationToken::new()).for_download();
        let download = async |id: u64| {
            let url = format!("https://classroom.its.ac.id/mod/resource/view.php?id={id}");
            connection
                .classroom_download_material(&url, None, folder.path(), &context)
                .await
                .map(|saved| saved.filename)
        };
        assert_eq!(download(45).await, Err(UNAVAILABLE.into()));
        assert_eq!(
            *asked.lock().unwrap(),
            [
                "/mod/resource/view.php?id=45&redirect=1",
                "/course/view.php?id=9"
            ]
        );
        assert_eq!(download(47).await, Err(WEB_PAGE.into()));
        assert!(files_in(folder.path()).is_empty());
        assert_eq!(download(46).await, Ok("other.pdf".into()));
        let page = "https://classroom.its.ac.id/mod/page/view.php?id=45";
        assert_eq!(
            connection.classroom_material_page(page, &context).await,
            Err(UNAVAILABLE.into())
        );
    }

    #[tokio::test]
    async fn nothing_is_read_from_another_site() {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        let server = stand_in::serve(move |path, _, stream| {
            log.lock().unwrap().push(path.to_owned());
            let head = match path {
                "/mod/resource/view.php?id=45&redirect=1" => FOUND_SLIDES,
                // The one other site this connection may send requests to.
                "/pluginfile.php/1/mod_resource/content/1/slides.pdf" => {
                    "303 See Other\r\nLocation: https://my.its.ac.id/slides.pdf"
                }
                _ => "303 See Other\r\nLocation: https://example.com/page",
            };
            stand_in::reply(stream, head, "");
        });
        let connection = stand_in::classroom(server, Duration::from_secs(20));
        let folder = tempfile::tempdir().unwrap();
        let context = Context::new(CancellationToken::new()).for_download();
        let download = connection
            .classroom_download_material(SLIDES, None, folder.path(), &context)
            .await;
        assert_eq!(download.unwrap_err(), SESSION_EXPIRED);
        assert!(files_in(folder.path()).is_empty());
        let page = "https://classroom.its.ac.id/mod/page/view.php?id=45";
        assert_eq!(
            connection.classroom_material_page(page, &context).await,
            Err(WEB_PAGE.into())
        );
        assert_eq!(
            *asked.lock().unwrap(),
            [
                "/mod/resource/view.php?id=45&redirect=1",
                "/pluginfile.php/1/mod_resource/content/1/slides.pdf",
                "/mod/page/view.php?id=45"
            ]
        );
    }

    #[test]
    fn extract_material_page_reads_safe_blocks_and_filters_unsafe_links() {
        let html = r#"
            <html><body>
              <div id="page-header"><h1>Assignment 2 Instructions</h1></div>
              <div id="region-main">
                <div role="main">
                  <div class="box generalbox centerclearfix">
                    <h3>Overview</h3>
                    <p>Read the <strong>guide</strong> at <a href="https://example.org/spec">Spec</a> and ignore <a href="javascript:alert(1)">bad</a>.</p>
                    <ul><li>Step one</li><li>Step <code>two</code></li></ul>
                    <pre>sha256sum disk.img</pre>
                    <script>alert('xss')</script>
                  </div>
                  <div class="modified">Last modified: Saturday, 5 December 2026, 10:12 AM</div>
                </div>
              </div>
            </body></html>
        "#;
        let page = extract_material_page(
            html,
            &origin(),
            "https://classroom.its.ac.id/mod/page/view.php?id=55",
        );
        assert_eq!(page.title, "Assignment 2 Instructions");
        assert_eq!(
            page.modified.as_deref(),
            Some("Last modified: Saturday, 5 December 2026, 10:12 AM")
        );
        assert_eq!(page.blocks.len(), 4);
        assert_eq!(
            page.blocks[0],
            PageBlock::Heading {
                level: 3,
                text: "Overview".into()
            }
        );
        // Script content must never appear, and javascript: links must have no href.
        let serialized = serde_json::to_string(&page.blocks).unwrap();
        assert!(!serialized.contains("alert"));
        assert!(serialized.contains("https://example.org/spec"));
    }

    #[test]
    fn safe_filename_and_content_disposition_strip_traversal() {
        assert_eq!(
            content_disposition_filename(r#"inline; filename="Week 03: Slides.pdf""#).as_deref(),
            Some("Week 03: Slides.pdf")
        );
        assert_eq!(
            content_disposition_filename("attachment; filename*=UTF-8''Materi%201.pdf").as_deref(),
            Some("Materi 1.pdf")
        );
        assert_eq!(safe_filename("../../etc/passwd"), "passwd");
        assert_eq!(
            safe_filename("Week 03: Slides?.pdf"),
            "Week 03_ Slides_.pdf"
        );
        assert_eq!(safe_filename("notes\u{202E}fdp.exe"), "notesfdp.exe");
        assert_eq!(safe_filename("CON.pdf"), "_CON.pdf");
        assert_eq!(safe_filename("nul"), "_nul");
        assert_eq!(
            ensure_extension("Lecture 1", "application/pdf"),
            "Lecture 1.pdf"
        );
    }

    #[test]
    fn extract_material_page_bounds_deeply_nested_html() {
        let depth = MAX_HTML_DEPTH + 40;
        let html = format!(
            r#"<div id="region-main"><div class="generalbox">{}<p>deep</p>{}</div></div>"#,
            "<div>".repeat(depth),
            "</div>".repeat(depth)
        );
        let page = extract_material_page(
            &html,
            &origin(),
            "https://classroom.its.ac.id/mod/page/view.php?id=10",
        );
        assert!(page.blocks.is_empty());
    }

    #[test]
    fn resource_file_url_only_accepts_same_origin_pluginfile() {
        let ok = r#"<a href="https://classroom.its.ac.id/pluginfile.php/123/mod_resource/content/1/slides.pdf">Slides</a>"#;
        assert!(resource_file_url(ok, &origin()).is_some());
        let evil = r#"<a href="https://evil.example/pluginfile.php/1/a.pdf">Evil</a>"#;
        assert!(resource_file_url(evil, &origin()).is_none());
    }

    #[test]
    fn extract_material_page_preserves_line_breaks_and_tables() {
        let html = r#"
            <div id="region-main"><div class="generalbox">
              <p>Line one<br>Line two<br><br>Second paragraph</p>
              <table><tr><th>Part</th><th>Weight</th></tr><tr><td>Report</td><td>60%</td></tr></table>
            </div></div>
        "#;
        let page = extract_material_page(
            html,
            &origin(),
            "https://classroom.its.ac.id/mod/page/view.php?id=9",
        );
        assert_eq!(page.blocks.len(), 3);
        assert!(matches!(
            &page.blocks[0],
            PageBlock::Paragraph { runs } if runs.iter().any(|r| r.br)
        ));
        assert!(matches!(
            &page.blocks[2],
            PageBlock::Table { headers, rows } if headers == &["Part", "Weight"] && rows.len() == 1
        ));
    }
}
