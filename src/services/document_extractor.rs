use std::io::{Cursor, Read};

use calamine::{Reader, open_workbook_auto_from_rs};
use quick_xml::Reader as XmlReader;
use quick_xml::events::Event;
use zip::ZipArchive;

use crate::config::services::{MarkItDown, Ocr};
use crate::jobs::extract_searchable_text;
use crate::services::{markitdown, ocr};

/// PostgreSQL `tsvector` caps out at ~1 MiB; keep extracted text safely under that limit.
const MAX_CONTENT_BYTES: usize = 400_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtractorKind {
    PlainText,
    Html,
    Excel,
    Docx,
    Pptx,
    MarkItDown,
    Ocr,
    Unsupported,
}

impl ExtractorKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PlainText => "plain_text",
            Self::Html => "html",
            Self::Excel => "excel",
            Self::Docx => "docx",
            Self::Pptx => "pptx",
            Self::MarkItDown => "markitdown",
            Self::Ocr => "ocr",
            Self::Unsupported => "unsupported",
        }
    }

    #[must_use]
    pub const fn content_format(self) -> &'static str {
        match self {
            Self::MarkItDown | Self::Ocr => "markdown",
            _ => "text",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExtractedDocument {
    pub extractor: ExtractorKind,
    pub content_format: &'static str,
    pub content: String,
}

#[must_use]
pub fn detect_extractor(extension: &str, mime_type: &str) -> ExtractorKind {
    let ext = extension.trim().trim_start_matches('.').to_ascii_lowercase();
    let mime = mime_type.trim().to_ascii_lowercase();

    match ext.as_str() {
        "pdf" => ExtractorKind::MarkItDown,
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tif" | "tiff" | "avif" | "heic" => ExtractorKind::Ocr,
        "docx" => ExtractorKind::Docx,
        "pptx" => ExtractorKind::Pptx,
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => ExtractorKind::Excel,
        "html" | "htm" => ExtractorKind::Html,
        "txt" | "md" | "markdown" | "csv" | "tsv" | "json" | "xml" | "log" | "yaml" | "yml" | "toml" | "ini"
        | "conf" | "sql" | "rs" | "js" | "ts" | "jsx" | "tsx" | "py" | "php" | "go" | "java" | "c" | "h" | "cpp"
        | "css" | "scss" | "sh" => ExtractorKind::PlainText,
        _ => {
            if mime == "application/pdf" {
                ExtractorKind::MarkItDown
            } else if mime.starts_with("image/") && mime != "image/svg+xml" {
                ExtractorKind::Ocr
            } else if mime == "application/vnd.openxmlformats-officedocument.wordprocessingml.document" {
                ExtractorKind::Docx
            } else if mime == "application/vnd.openxmlformats-officedocument.presentationml.presentation" {
                ExtractorKind::Pptx
            } else if mime == "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                || mime == "application/vnd.ms-excel"
                || mime == "application/vnd.oasis.opendocument.spreadsheet"
            {
                ExtractorKind::Excel
            } else if mime == "text/html" {
                ExtractorKind::Html
            } else if mime.starts_with("text/")
                || mime == "application/json"
                || mime == "application/xml"
                || mime == "application/javascript"
            {
                ExtractorKind::PlainText
            } else {
                ExtractorKind::Unsupported
            }
        }
    }
}

pub async fn extract_bytes(
    kind: ExtractorKind,
    bytes: Vec<u8>,
    filename: &str,
    mime_type: &str,
    markitdown_config: &MarkItDown,
    ocr_config: &Ocr,
) -> laravel::Result<ExtractedDocument> {
    let raw = match kind {
        ExtractorKind::MarkItDown => {
            let mime = if mime_type.is_empty() {
                "application/pdf"
            } else {
                mime_type
            };
            markitdown::convert_to_markdown(markitdown_config, bytes, filename, mime).await?
        }
        ExtractorKind::Ocr => {
            let mime = if mime_type.is_empty() { "image/png" } else { mime_type };
            ocr::extract_markdown(ocr_config, &bytes, mime).await?
        }
        ExtractorKind::PlainText
        | ExtractorKind::Html
        | ExtractorKind::Excel
        | ExtractorKind::Docx
        | ExtractorKind::Pptx => laravel::task::spawn_blocking(move || extract_local(kind, &bytes)).await??,
        ExtractorKind::Unsupported => String::new(),
    };

    let content = normalize_and_truncate(&raw, matches!(kind, ExtractorKind::MarkItDown | ExtractorKind::Ocr));
    Ok(ExtractedDocument {
        extractor: kind,
        content_format: kind.content_format(),
        content,
    })
}

pub fn extract_local(kind: ExtractorKind, bytes: &[u8]) -> laravel::Result<String> {
    match kind {
        ExtractorKind::PlainText => Ok(String::from_utf8_lossy(bytes).into_owned()),
        ExtractorKind::Html => {
            let html = String::from_utf8_lossy(bytes);
            Ok(extract_searchable_text(&html))
        }
        ExtractorKind::Excel => extract_excel(bytes),
        ExtractorKind::Docx => extract_docx(bytes),
        ExtractorKind::Pptx => extract_pptx(bytes),
        ExtractorKind::MarkItDown | ExtractorKind::Ocr | ExtractorKind::Unsupported => Ok(String::new()),
    }
}

fn extract_excel(bytes: &[u8]) -> laravel::Result<String> {
    let cursor = Cursor::new(bytes);
    let mut workbook = open_workbook_auto_from_rs(cursor)
        .map_err(|error| laravel::Error::msg(format!("無法解析 Excel 檔案: {error}")))?;

    let mut out = String::new();
    for sheet_name in workbook.sheet_names() {
        let Ok(range) = workbook.worksheet_range(&sheet_name) else {
            continue;
        };
        if range.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&sheet_name);
        out.push('\n');

        for row in range.rows() {
            let cells: Vec<String> = row
                .iter()
                .map(std::string::ToString::to_string)
                .map(|cell| cell.trim().to_owned())
                .filter(|cell| !cell.is_empty())
                .collect();
            if !cells.is_empty() {
                out.push_str(&cells.join("\t"));
                out.push('\n');
            }
        }
    }

    Ok(out)
}

fn extract_docx(bytes: &[u8]) -> laravel::Result<String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| laravel::Error::msg(format!("無法開啟 DOCX 壓縮檔: {error}")))?;

    let mut entry_names: Vec<String> = (0..archive.len())
        .filter_map(|index| {
            archive
                .by_index(index)
                .ok()
                .and_then(|entry| entry.name().ok().map(|name| name.into_owned()))
        })
        .filter(|name| {
            name == "word/document.xml"
                || (name.starts_with("word/header") && name.ends_with(".xml"))
                || (name.starts_with("word/footer") && name.ends_with(".xml"))
        })
        .collect();

    entry_names.sort_by_key(|name| (name != "word/document.xml", name.clone()));

    let mut out = String::new();
    for name in entry_names {
        let mut xml = String::new();
        archive
            .by_name(&name)
            .map_err(|error| laravel::Error::msg(format!("無法讀取 DOCX 區段 {name}: {error}")))?
            .read_to_string(&mut xml)
            .map_err(|error| laravel::Error::msg(format!("無法解碼 DOCX 區段 {name}: {error}")))?;

        let text = extract_ooxml_text(&xml, "t", "p", "br", "tab", "tc")?;
        if !text.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&text);
        }
    }

    Ok(out)
}

fn extract_pptx(bytes: &[u8]) -> laravel::Result<String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| laravel::Error::msg(format!("無法開啟 PPTX 壓縮檔: {error}")))?;

    let mut slides: Vec<(u32, String)> = Vec::new();
    let mut notes: Vec<(u32, String)> = Vec::new();

    for index in 0..archive.len() {
        let Ok(entry) = archive.by_index(index) else {
            continue;
        };
        let Ok(name) = entry.name().map(|name| name.into_owned()) else {
            continue;
        };
        if let Some(num) = parse_numbered_xml(&name, "ppt/slides/slide", ".xml") {
            slides.push((num, name));
        } else if let Some(num) = parse_numbered_xml(&name, "ppt/notesSlides/notesSlide", ".xml") {
            notes.push((num, name));
        }
    }

    slides.sort_by_key(|(num, _)| *num);
    notes.sort_by_key(|(num, _)| *num);

    let mut out = String::new();
    for (_, name) in slides.into_iter().chain(notes) {
        let mut xml = String::new();
        archive
            .by_name(&name)
            .map_err(|error| laravel::Error::msg(format!("無法讀取 PPTX 投影片 {name}: {error}")))?
            .read_to_string(&mut xml)
            .map_err(|error| laravel::Error::msg(format!("無法解碼 PPTX 投影片 {name}: {error}")))?;

        let text = extract_ooxml_text(&xml, "t", "p", "br", "tab", "tc")?;
        if !text.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&text);
        }
    }

    Ok(out)
}

fn parse_numbered_xml(name: &str, prefix: &str, suffix: &str) -> Option<u32> {
    name.strip_prefix(prefix)?.strip_suffix(suffix)?.parse().ok()
}

fn extract_ooxml_text(
    xml: &str,
    text_tag: &str,
    para_tag: &str,
    br_tag: &str,
    tab_tag: &str,
    cell_tag: &str,
) -> laravel::Result<String> {
    let mut reader = XmlReader::from_str(xml);
    let mut in_text = false;
    let mut out = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let local = event.local_name();
                if local.as_ref() == text_tag {
                    in_text = true;
                } else if local.as_ref() == br_tag {
                    out.push('\n');
                } else if local.as_ref() == tab_tag {
                    out.push('\t');
                }
            }
            Ok(Event::Empty(event)) => {
                let local = event.local_name();
                if local.as_ref() == br_tag {
                    out.push('\n');
                } else if local.as_ref() == tab_tag {
                    out.push('\t');
                }
            }
            Ok(Event::Text(event)) if in_text => {
                let unescaped = quick_xml::escape::unescape(event.as_ref())
                    .map_err(|error| laravel::Error::msg(format!("無法還原 XML 跳脫字元: {error}")))?;
                out.push_str(&unescaped);
            }
            Ok(Event::GeneralRef(event)) if in_text => {
                if let Some(ch) = event
                    .resolve_char_ref()
                    .map_err(|error| laravel::Error::msg(format!("無法還原 XML 字元參照: {error}")))?
                {
                    out.push(ch);
                } else if let Some(resolved) = quick_xml::escape::resolve_xml_entity(event.as_ref()) {
                    out.push_str(resolved);
                }
            }
            Ok(Event::End(event)) => {
                let local = event.local_name();
                if local.as_ref() == text_tag {
                    in_text = false;
                } else if local.as_ref() == para_tag {
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                } else if local.as_ref() == cell_tag && !out.ends_with('\t') && !out.ends_with('\n') {
                    out.push('\t');
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => return Err(laravel::Error::msg(format!("XML 解析失敗: {error}"))),
            _ => {}
        }
    }

    Ok(out)
}

fn normalize_and_truncate(raw: &str, preserve_markdown: bool) -> String {
    let cleaned = raw.replace('\0', "").replace("\r\n", "\n").replace('\r', "\n");
    let normalized = if preserve_markdown {
        let mut lines = Vec::new();
        let mut blank_run = 0usize;
        for line in cleaned.lines() {
            let trimmed = line.trim_end();
            if trimmed.is_empty() {
                blank_run += 1;
                if blank_run <= 1 && !lines.is_empty() {
                    lines.push("");
                }
            } else {
                blank_run = 0;
                lines.push(trimmed);
            }
        }
        lines.join("\n").trim().to_owned()
    } else {
        cleaned
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    };

    if normalized.len() <= MAX_CONTENT_BYTES {
        return normalized;
    }

    let mut end = MAX_CONTENT_BYTES;
    while end > 0 && !normalized.is_char_boundary(end) {
        end -= 1;
    }
    normalized[..end].to_owned()
}
