//! Bounded offline Word preview and copy export. The source package is immutable.
use std::{collections::HashSet, io::{Cursor, Read, Write}, ops::Range};
use quick_xml::{events::Event, name::ResolveResult, reader::NsReader};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use xml::reader::{EventReader, XmlEvent};

#[path = "knowledge_word_layout.rs"]
mod knowledge_word_layout;

#[path = "knowledge_word_pdf_text.rs"]
mod pdf_text;

const MAX_PACKAGE: usize = 32 * 1024 * 1024;
const MAX_XML: usize = 8 * 1024 * 1024;
const MAX_EXPANDED: u64 = 128 * 1024 * 1024;
const MAX_PARTS: usize = 4096;
const MAX_REL_XML: usize = 1024 * 1024;
const MAX_REL_TOTAL: usize = 8 * 1024 * 1024;
const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const MAX_DEPTH: usize = 128;
const MAX_PARAGRAPHS: usize = 100_000;
const WORD_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const STRICT_WORD_NS: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";

#[derive(Debug, PartialEq, Eq)]
pub enum WordError { Bounds, Package, Integrity, UnsafePart, Xml, Unsupported }

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct WordPreview {
    pub paragraphs: Vec<String>,
    // Layout HTML is a bounded local approximation, never an executable document.
    pub text_only: bool,
    pub layout_html: String,
    pub layout_limits: Vec<&'static str>,
    pub editable_paragraphs: Vec<usize>,
}

pub fn preview_docx(bytes: &[u8]) -> Result<WordPreview, WordError> {
    let mut source = open_docx(bytes)?;
    let mut preview = parse_body(&source.document)?;
    (preview.layout_html, preview.layout_limits) = knowledge_word_layout::render(&mut source)?;
    preview.text_only = false;
    if !source.signed && preview.paragraphs.len() <= MAX_EDIT_PARAGRAPHS {
        if let Ok(spans) = simple_paragraph_spans(&source.document) {
            if spans.len() == preview.paragraphs.len() {
                preview.editable_paragraphs.extend(spans.iter().enumerate().filter_map(|(index, span)| {
                    span.as_ref().map(|_| index)
                }));
            }
        }
    }
    Ok(preview)
}

fn preview_verified_docx(bytes: &[u8], expected_sha256: &str) -> Result<WordPreview, WordError> {
    if bytes.is_empty() || bytes.len() > MAX_PACKAGE { return Err(WordError::Bounds); }
    if expected_sha256.len() != 64 || !expected_sha256.eq_ignore_ascii_case(&format!("{:x}", Sha256::digest(bytes))) {
        return Err(WordError::Integrity);
    }
    preview_docx(bytes)
}

struct WordPackage<'a> {
    archive: zip::ZipArchive<Cursor<&'a [u8]>>,
    document: Vec<u8>,
    signed: bool,
}

fn open_docx(bytes: &[u8]) -> Result<WordPackage<'_>, WordError> {
    if bytes.is_empty() || bytes.len() > MAX_PACKAGE { return Err(WordError::Bounds); }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| WordError::Package)?;
    if archive.len() > MAX_PARTS { return Err(WordError::Bounds); }
    let mut names = HashSet::new();
    let mut total = 0u64;
    let mut document = None;
    let mut signed = false;
    let mut relationship_bytes = 0usize;
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).map_err(|_| WordError::Package)?;
        let name = part.name().to_owned();
        let clean = name.trim_end_matches('/');
        if clean.is_empty() || clean.starts_with('/') || clean.contains('\\') || clean.contains(':')
            || clean.split('/').any(|p| p.is_empty() || p == "." || p == "..")
            || !names.insert(clean.to_ascii_lowercase()) {
            return Err(WordError::UnsafePart);
        }
        let lower = clean.to_ascii_lowercase();
        signed |= lower == "_xmlsignatures" || lower.starts_with("_xmlsignatures/");
        if lower.contains("vbaproject") || lower.starts_with("word/embeddings/")
            || lower.starts_with("word/activex/") { return Err(WordError::UnsafePart); }
        total = total.checked_add(part.size()).ok_or(WordError::Bounds)?;
        if total > MAX_EXPANDED { return Err(WordError::Bounds); }
        if lower.ends_with(".rels") {
            if part.size() > MAX_REL_XML as u64 { return Err(WordError::Bounds); }
            let mut raw = Vec::new();
            (&mut part).take((MAX_REL_XML + 1) as u64).read_to_end(&mut raw).map_err(|_| WordError::Package)?;
            if raw.len() > MAX_REL_XML || raw.len() as u64 != part.size() { return Err(WordError::Bounds); }
            relationship_bytes = relationship_bytes.checked_add(raw.len()).ok_or(WordError::Bounds)?;
            if relationship_bytes > MAX_REL_TOTAL { return Err(WordError::Bounds); }
            reject_external_relationships(&raw)?;
        } else if name == "word/document.xml" {
            if part.size() > MAX_XML as u64 { return Err(WordError::Bounds); }
            let mut raw = Vec::new();
            (&mut part).take((MAX_XML + 1) as u64).read_to_end(&mut raw).map_err(|_| WordError::Package)?;
            if raw.len() > MAX_XML { return Err(WordError::Bounds); }
            document = Some(raw);
        }
    }
    if !names.contains("[content_types].xml") || !names.contains("_rels/.rels") {
        return Err(WordError::Package);
    }
    Ok(WordPackage { archive, document: document.ok_or(WordError::Package)?, signed })
}

// Reject external relationships, including linked images and attached
// templates, before handing an untrusted package to any future editor.
// Inspect all relationship parts, not merely the main document's links.
fn reject_external_relationships(raw: &[u8]) -> Result<(), WordError> {
    let source = std::str::from_utf8(raw).map_err(|_| WordError::Unsupported)?;
    if source.contains("<!DOCTYPE") || source.contains("<!ENTITY") { return Err(WordError::UnsafePart); }
    let mut depth = 0usize;
    let mut root_seen = false;
    for event in EventReader::new(source.as_bytes()) {
        match event.map_err(|_| WordError::Xml)? {
            XmlEvent::StartElement { name, attributes, .. } => {
                depth += 1;
                if name.namespace.as_deref() != Some(REL_NS) { return Err(WordError::UnsafePart); }
                match (depth, name.local_name.as_str()) {
                    (1, "Relationships") if !root_seen => root_seen = true,
                    (2, "Relationship") => {
                        let mut target = None;
                        for attr in attributes {
                            match attr.name.local_name.as_str() {
                                "TargetMode" if attr.name.namespace.is_some() || attr.value != "Internal" =>
                                    return Err(WordError::UnsafePart),
                                "Target" => {
                                    if attr.name.namespace.is_some() || target.replace(attr.value).is_some() {
                                        return Err(WordError::UnsafePart);
                                    }
                                }
                                _ => {}
                            }
                        }
                        // Missing TargetMode defaults to Internal, but a URI
                        // with an external authority or scheme is not an OPC
                        // internal part target. Never trust the mode alone.
                        if !target.as_deref().is_some_and(is_internal_relationship_target) {
                            return Err(WordError::UnsafePart);
                        }
                    }
                    _ => return Err(WordError::UnsafePart),
                }
            }
            XmlEvent::EndElement { .. } => depth = depth.checked_sub(1).ok_or(WordError::Xml)?,
            XmlEvent::Characters(value) | XmlEvent::CData(value) if !value.trim().is_empty() =>
                return Err(WordError::Xml),
            _ => {}
        }
    }
    if !root_seen || depth != 0 { return Err(WordError::Xml); }
    Ok(())
}

// Accept relative part references (including ../) and package-root
// references. Reject ambiguous separators and encoded URI delimiters;
// do not percent-decode repeatedly or resolve a target against a network URL.
fn is_internal_relationship_target(target: &str) -> bool {
    if target.is_empty() || target.trim() != target || target.starts_with("//")
        || target.contains([':', '\\']) || target.chars().any(char::is_control) {
        return false;
    }
    let bytes = target.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let Some(pair) = bytes.get(i + 1..i + 3) else { return false };
            let Ok(hex) = std::str::from_utf8(pair) else { return false };
            let Ok(value) = u8::from_str_radix(hex, 16) else { return false };
            if !pair.iter().all(u8::is_ascii_hexdigit)
                || matches!(value, b':' | b'/' | b'\\' | b'%')
                || value.is_ascii_control() {
                return false;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    true
}

fn word_name(name: &xml::name::OwnedName) -> bool {
    matches!(name.namespace.as_deref(), Some(WORD_NS | STRICT_WORD_NS))
}

fn parse_body(raw: &[u8]) -> Result<WordPreview, WordError> {
    // OOXML body parts are required to be Unicode. Reject declarations capable
    // of defining custom entities, and avoid accepting ambiguous encodings.
    let source = std::str::from_utf8(raw).map_err(|_| WordError::Unsupported)?;
    if source.contains("<!DOCTYPE") || source.contains("<!ENTITY") { return Err(WordError::UnsafePart); }
    let mut paragraphs = Vec::new();
    let mut paragraph = None::<String>;
    let mut depth = 0usize;
    let mut body_depth = None;
    let mut text_depth = None;
    let mut seen_document = false;
    let mut seen_body = false;
    for event in EventReader::new(source.as_bytes()) {
        match event.map_err(|_| WordError::Xml)? {
            XmlEvent::StartElement { name, .. } => {
                depth += 1;
                if depth > MAX_DEPTH { return Err(WordError::Bounds); }
                if depth == 1 {
                    if !word_name(&name) || name.local_name != "document" { return Err(WordError::Unsupported); }
                    seen_document = true;
                }
                if !word_name(&name) { continue; }
                match name.local_name.as_str() {
                    "body" if depth == 2 && !seen_body => { body_depth = Some(depth); seen_body = true; }
                    "p" if body_depth.is_some() => {
                        if paragraph.is_some() { return Err(WordError::Unsupported); }
                        paragraph = Some(String::new());
                    }
                    "t" if paragraph.is_some() => text_depth = Some(depth),
                    "tab" if paragraph.is_some() => paragraph.as_mut().unwrap().push('\t'),
                    "br" | "cr" if paragraph.is_some() => paragraph.as_mut().unwrap().push('\n'),
                    _ => {}
                }
            }
            XmlEvent::Characters(value) | XmlEvent::CData(value) | XmlEvent::Whitespace(value)
                if text_depth.is_some() => {
                paragraph.as_mut().ok_or(WordError::Xml)?.push_str(&value);
            }
            XmlEvent::EndElement { name } => {
                if text_depth == Some(depth) { text_depth = None; }
                if word_name(&name) && name.local_name == "p" && body_depth.is_some() {
                    if paragraphs.len() >= MAX_PARAGRAPHS { return Err(WordError::Bounds); }
                    paragraphs.push(paragraph.take().ok_or(WordError::Xml)?);
                }
                if body_depth == Some(depth) { body_depth = None; }
                depth = depth.checked_sub(1).ok_or(WordError::Xml)?;
            }
            _ => {}
        }
    }
    if !seen_document || !seen_body || depth != 0 || paragraph.is_some() { return Err(WordError::Xml); }
    Ok(WordPreview { paragraphs, text_only: true, layout_html: String::new(), layout_limits: Vec::new(), editable_paragraphs: Vec::new() })
}

const MAX_EDIT_BYTES: usize = 512 * 1024;
const MAX_EDIT_PARAGRAPHS: usize = 4_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum WordElement { Body, Paragraph, ParagraphProperties, Run, RunProperties, Text, Other }

#[derive(Default)]
struct PendingParagraph {
    simple: bool,
    run_seen: bool,
    text: Option<TextSpan>,
}

struct TextSpan {
    bytes: Range<usize>,
    preserve_spaces: bool,
}

fn simple_paragraph_spans(document: &[u8]) -> Result<Vec<Option<TextSpan>>, WordError> {
    let mut reader = NsReader::from_reader(document);
    let mut stack = Vec::new();
    let mut paragraphs = Vec::new();
    let mut pending = None::<PendingParagraph>;
    loop {
        let before = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|_| WordError::Xml)?;
        let empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(tag) | Event::Empty(tag) => {
                let (namespace, name) = reader.resolver().resolve_element(tag.name());
                let word = matches!(namespace, ResolveResult::Bound(ns)
                    if ns.as_ref() == WORD_NS.as_bytes() || ns.as_ref() == STRICT_WORD_NS.as_bytes());
                let element = if word {
                    match name.as_ref() {
                        b"body" => WordElement::Body,
                        b"p" => WordElement::Paragraph,
                        b"pPr" => WordElement::ParagraphProperties,
                        b"r" => WordElement::Run,
                        b"rPr" => WordElement::RunProperties,
                        b"t" => WordElement::Text,
                        _ => WordElement::Other,
                    }
                } else { WordElement::Other };
                if element == WordElement::Paragraph && stack.get(1) == Some(&WordElement::Body) {
                    if empty { paragraphs.push(None); }
                    else { pending = Some(PendingParagraph { simple: stack.len() == 2, ..Default::default() }); }
                } else if let Some(p) = pending.as_mut().filter(|p| p.simple) {
                    match (stack.as_slice(), element) {
                        ([_, _, WordElement::Paragraph], WordElement::ParagraphProperties)
                        | ([_, _, WordElement::Paragraph, WordElement::Run], WordElement::RunProperties) => {}
                        ([_, _, WordElement::Paragraph], WordElement::Run) if !p.run_seen && !empty => {
                            p.run_seen = true;
                        }
                        ([_, _, WordElement::Paragraph, WordElement::Run], WordElement::Text)
                            if p.text.is_none() && !empty => {
                            let space = tag.try_get_attribute("xml:space").map_err(|_| WordError::Xml)?;
                            let preserve_spaces = space.is_some_and(|value| value.value.as_ref() == b"preserve");
                            let start = reader.buffer_position() as usize;
                            p.text = Some(TextSpan { bytes: start..start, preserve_spaces });
                        }
                        ([_, _, WordElement::Paragraph], _)
                        | ([_, _, WordElement::Paragraph, WordElement::Run], _)
                        | ([_, _, WordElement::Paragraph, WordElement::Run, WordElement::Text], _) => p.simple = false,
                        _ => {}
                    }
                }
                if !empty { stack.push(element); }
            }
            Event::End(_) => match stack.pop().ok_or(WordError::Xml)? {
                WordElement::Text if stack.as_slice().ends_with(&[WordElement::Paragraph, WordElement::Run]) => {
                    if let Some(span) = pending.as_mut().filter(|p| p.simple).and_then(|p| p.text.as_mut()) {
                        span.bytes.end = before;
                    }
                }
                WordElement::Paragraph if stack.get(1) == Some(&WordElement::Body) => {
                    let p = pending.take().ok_or(WordError::Xml)?;
                    paragraphs.push(p.text.filter(|_| p.simple));
                }
                _ => {}
            },
            Event::Comment(_) | Event::PI(_) if stack.last() == Some(&WordElement::Text) => {
                if let Some(p) = pending.as_mut() { p.simple = false; }
            }
            Event::DocType(_) => return Err(WordError::UnsafePart),
            Event::Eof => return Ok(paragraphs),
            _ => {}
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParagraphEdit {
    index: usize,
    text: String,
}

fn create_formatted_copy(bytes: &[u8], edits: &[ParagraphEdit]) -> Result<Vec<u8>, WordError> {
    if edits.is_empty() || edits.len() > MAX_EDIT_PARAGRAPHS { return Err(WordError::Bounds); }
    let mut source = open_docx(bytes)?;
    if source.signed { return Err(WordError::Unsupported); }
    let mut expected = parse_body(&source.document)?.paragraphs;
    if expected.len() > MAX_EDIT_PARAGRAPHS { return Err(WordError::Bounds); }
    let spans = simple_paragraph_spans(&source.document)?;
    if spans.len() != expected.len() { return Err(WordError::Xml); }

    let mut indices = edits.iter().collect::<Vec<_>>();
    indices.sort_unstable_by_key(|edit| edit.index);
    let mut previous = None;
    let mut copied_through = 0;
    let mut document = Vec::with_capacity(source.document.len());
    for edit in indices {
        validate_edit_text(&edit.text)?;
        let span = spans.get(edit.index).and_then(Option::as_ref).ok_or(WordError::Unsupported)?;
        if previous == Some(edit.index) || edit.text.contains(['\n', '\t']) ||
            (!span.preserve_spaces && edit.text.trim_matches(' ') != edit.text) {
            return Err(WordError::Unsupported);
        }
        previous = Some(edit.index);
        document.extend_from_slice(source.document.get(copied_through..span.bytes.start).ok_or(WordError::Xml)?);
        document.extend_from_slice(quick_xml::escape::escape(&edit.text).as_bytes());
        copied_through = span.bytes.end;
        if document.len() > MAX_XML { return Err(WordError::Bounds); }
        expected[edit.index].clone_from(&edit.text);
    }
    document.extend_from_slice(source.document.get(copied_through..).ok_or(WordError::Xml)?);
    if document.len() > MAX_XML { return Err(WordError::Bounds); }

    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.archive.len() {
        let part = source.archive.by_index(index).map_err(|_| WordError::Package)?;
        if part.name() == "word/document.xml" {
            let options = zip::write::SimpleFileOptions::default().compression_method(part.compression());
            output.start_file(part.name(), options).map_err(|_| WordError::Package)?;
            output.write_all(&document).map_err(|_| WordError::Package)?;
        } else {
            output.raw_copy_file(part).map_err(|_| WordError::Package)?;
        }
    }
    let copy = output.finish().map_err(|_| WordError::Package)?.into_inner();
    // Verify the rewritten package independently of the reading layout.
    let verified = open_docx(&copy)?;
    if parse_body(&verified.document)?.paragraphs != expected { return Err(WordError::Xml); }
    Ok(copy)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativeCreateFormattedCopy(
    env: jni::JNIEnv,
    _class: jni::objects::JClass,
    source: jni::objects::JByteArray,
    changes: jni::objects::JByteArray,
) -> jni::sys::jbyteArray {
    let result = std::panic::catch_unwind(|| {
        let source_len = env.get_array_length(&source).ok()? as usize;
        let changes_len = env.get_array_length(&changes).ok()? as usize;
        if source_len > MAX_PACKAGE || changes_len > MAX_EDIT_BYTES { return None; }
        let source = env.convert_byte_array(&source).ok()?;
        let changes = env.convert_byte_array(&changes).ok()?;
        let edits: Vec<ParagraphEdit> = serde_json::from_slice(&changes).ok()?;
        create_formatted_copy(&source, &edits).ok()
    }).ok().flatten();
    result.and_then(|bytes| env.byte_array_from_slice(&bytes).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn validate_edit_text(text: &str) -> Result<(), WordError> {
    if text.len() > MAX_EDIT_BYTES || text.split('\n').count() > MAX_EDIT_PARAGRAPHS {
        return Err(WordError::Bounds);
    }
    if text.chars().any(|c| !matches!(c, '\t' | '\n' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')) {
        return Err(WordError::Xml);
    }
    Ok(())
}

// Export a NEW package, never rewrite any part or relationship from the input.
// This intentionally represents plain text, not the original Word layout.
pub fn create_text_docx(text: &str) -> Result<Vec<u8>, WordError> {
    validate_edit_text(text)?;
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#);
    for line in text.split('\n') {
        xml.push_str("<w:p><w:r>");
        for (index, segment) in line.split('\t').enumerate() {
            if index != 0 { xml.push_str("<w:tab/>"); }
            xml.push_str(r#"<w:t xml:space="preserve">"#);
            for ch in segment.chars() {
                match ch {
                    '&' => xml.push_str("&amp;"),
                    '<' => xml.push_str("&lt;"),
                    '>' => xml.push_str("&gt;"),
                    _ => xml.push(ch),
                }
            }
            xml.push_str("</w:t>");
            if xml.len() > MAX_XML { return Err(WordError::Bounds); }
        }
        xml.push_str("</w:r></w:p>");
    }
    xml.push_str("</w:body></w:document>");
    if xml.len() > MAX_XML { return Err(WordError::Bounds); }
    let types = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in [("[Content_Types].xml", types), ("_rels/.rels", rels), ("word/document.xml", xml.as_str())] {
        zip.start_file(name, options).map_err(|_| WordError::Package)?;
        zip.write_all(body.as_bytes()).map_err(|_| WordError::Package)?;
    }
    let bytes = zip.finish().map_err(|_| WordError::Package)?.into_inner();
    // Independent package reopening is mandatory before returning a copy.
    let preview = preview_docx(&bytes)?;
    if !preview.paragraphs.iter().map(String::as_str).eq(text.split('\n')) {
        return Err(WordError::Xml);
    }
    Ok(bytes)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativeCreateTextCopy(
    env: jni::JNIEnv,
    _class: jni::objects::JClass,
    input: jni::objects::JByteArray,
) -> jni::sys::jbyteArray {
    let Ok(length) = env.get_array_length(&input) else { return std::ptr::null_mut() };
    if length < 0 || length as usize > MAX_EDIT_BYTES { return std::ptr::null_mut(); }
    let Ok(bytes) = env.convert_byte_array(&input) else { return std::ptr::null_mut() };
    let result = std::panic::catch_unwind(|| {
        create_text_docx(std::str::from_utf8(&bytes).ok()?).ok()
    }).ok().flatten();
    result.and_then(|bytes| env.byte_array_from_slice(&bytes).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

// Complete line boundaries are shared by the native Android drawing adapter
// and the host regression. Never split a glyph line across two pages.
#[cfg(any(target_os = "android", test))]
fn pdf_page_spans(tops: &[i32], height: i32, maximum_pages: usize) -> Option<Vec<(i32, i32)>> {
    if height <= 0 || tops.len() < 2 || tops[0] != 0 ||
        tops.windows(2).any(|pair| pair[0] >= pair[1]) { return None; }
    let mut pages = Vec::new();
    let mut first = 0;
    while first + 1 < tops.len() {
        let mut end = first + 1;
        if tops[end] - tops[first] > height { return None; }
        while end + 1 < tops.len() && tops[end + 1] - tops[first] <= height {
            end += 1;
        }
        if pages.len() >= maximum_pages { return None; }
        pages.push((tops[first], tops[end]));
        first = end;
    }
    Some(pages)
}

#[cfg(target_os = "android")]
fn create_text_pdf(env: &mut jni::JNIEnv, text: &str) -> Option<Vec<u8>> {
    use jni::objects::{JObject, JValue};
    validate_edit_text(text).ok()?;
    const WIDTH: i32 = 595;
    const HEIGHT: i32 = 842;
    const MARGIN: i32 = 48;
    const BODY_WIDTH: i32 = WIDTH - 2 * MARGIN;
    const BODY_HEIGHT: i32 = HEIGHT - 2 * MARGIN;
    const MAX_PDF: usize = 32 * 1024 * 1024;
    let jtext = JObject::from(env.new_string(text).ok()?);
    let paint = env.new_object("android/text/TextPaint", "(I)V", &[JValue::Int(3)]).ok()?;
    env.call_method(&paint, "setTextSize", "(F)V", &[JValue::Float(12.0)]).ok()?;
    env.call_method(&paint, "setColor", "(I)V", &[JValue::Int(0xff000000u32 as i32)]).ok()?;
    let builder = env.call_static_method("android/text/StaticLayout$Builder", "obtain",
        "(Ljava/lang/CharSequence;IILandroid/text/TextPaint;I)Landroid/text/StaticLayout$Builder;",
        &[JValue::Object(&jtext), JValue::Int(0), JValue::Int(text.encode_utf16().count() as i32),
          JValue::Object(&paint), JValue::Int(BODY_WIDTH)]).ok()?.l().ok()?;
    env.call_method(&builder, "setLineSpacing", "(FF)Landroid/text/StaticLayout$Builder;",
        &[JValue::Float(3.0), JValue::Float(1.0)]).ok()?;
    // API 28+: fallback font metrics avoid clipping CJK/other scripts.
    let sdk = env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I").ok()?.i().ok()?;
    if sdk >= 28 {
        env.call_method(&builder, "setUseLineSpacingFromFallbacks", "(Z)Landroid/text/StaticLayout$Builder;",
            &[JValue::Bool(1)]).ok()?;
    }
    let layout = env.call_method(&builder, "build", "()Landroid/text/StaticLayout;", &[]).ok()?.l().ok()?;
    let count = env.call_method(&layout, "getLineCount", "()I", &[]).ok()?.i().ok()?;
    if !(1..=100_000).contains(&count) { return None; }
    let mut tops = Vec::with_capacity(count as usize + 1);
    for line in 0..=count {
        tops.push(env.call_method(&layout, "getLineTop", "(I)I", &[JValue::Int(line)]).ok()?.i().ok()?);
    }
    let pages = pdf_page_spans(&tops, BODY_HEIGHT, 512)?;
    let document = env.new_object("android/graphics/pdf/PdfDocument", "()V", &[]).ok()?;
    let output = (|| -> Option<Vec<u8>> {
        for (number, (top, bottom)) in pages.into_iter().enumerate() {
            // One local JNI frame per page; a long document does not retain
            // every Canvas, PageInfo or Page object until the native return.
            let drawn: jni::errors::Result<bool> = env.with_local_frame(16, |env| {
                let info_builder = env.new_object("android/graphics/pdf/PdfDocument$PageInfo$Builder",
                    "(III)V", &[JValue::Int(WIDTH), JValue::Int(HEIGHT), JValue::Int(number as i32 + 1)])?;
                let info = env.call_method(&info_builder, "create", "()Landroid/graphics/pdf/PdfDocument$PageInfo;", &[])?.l()?;
                let page = env.call_method(&document, "startPage",
                    "(Landroid/graphics/pdf/PdfDocument$PageInfo;)Landroid/graphics/pdf/PdfDocument$Page;", &[JValue::Object(&info)])?.l()?;
                let draw = (|| -> jni::errors::Result<bool> {
                    let canvas = env.call_method(&page, "getCanvas", "()Landroid/graphics/Canvas;", &[])?.l()?;
                    env.call_method(&canvas, "translate", "(FF)V",
                        &[JValue::Float(MARGIN as f32), JValue::Float((MARGIN - top) as f32)])?;
                    let visible = env.call_method(&canvas, "clipRect", "(FFFF)Z",
                        &[JValue::Float(0.0), JValue::Float(top as f32),
                          JValue::Float(BODY_WIDTH as f32), JValue::Float(bottom as f32)])?.z()?;
                    if visible {
                        env.call_method(&layout, "draw", "(Landroid/graphics/Canvas;)V", &[JValue::Object(&canvas)])?;
                    }
                    Ok(visible)
                })();
                // A failed draw still needs its page closed, before the document.
                if env.exception_check()? { env.exception_clear()?; }
                let finished = env.call_method(&document, "finishPage",
                    "(Landroid/graphics/pdf/PdfDocument$Page;)V", &[JValue::Object(&page)]);
                finished?;
                draw
            });
            if !drawn.ok()? { return None; }
        }
        let stream = env.new_object("java/io/ByteArrayOutputStream", "()V", &[]).ok()?;
        env.call_method(&document, "writeTo", "(Ljava/io/OutputStream;)V", &[JValue::Object(&stream)]).ok()?;
        let size = env.call_method(&stream, "size", "()I", &[]).ok()?.i().ok()?;
        if size <= 0 || size as usize > MAX_PDF { return None; }
        let array = env.call_method(&stream, "toByteArray", "()[B", &[]).ok()?.l().ok()?;
        let bytes = env.convert_byte_array(jni::objects::JByteArray::from(array)).ok()?;
        if bytes.len() != size as usize || !bytes.starts_with(b"%PDF-") ||
            !bytes[bytes.len().saturating_sub(32)..].windows(5).any(|w| w == b"%%EOF") {
            return None;
        }
        Some(bytes)
    })();
    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
    let closed = env.call_method(&document, "close", "()V", &[]).is_ok();
    if closed { output } else { None }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativeCreateTextPdf(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    input: jni::objects::JByteArray,
) -> jni::sys::jbyteArray {
    let Ok(length) = env.get_array_length(&input) else { return std::ptr::null_mut() };
    if length < 0 || length as usize > MAX_EDIT_BYTES { return std::ptr::null_mut(); }
    let Ok(bytes) = env.convert_byte_array(&input) else { return std::ptr::null_mut() };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let text = std::str::from_utf8(&bytes).ok()?;
        let pdf = create_text_pdf(&mut env, text)?;
        let characters = pdf_text::authored_characters(text);
        Some(pdf_text::correct_export(&pdf, &characters).unwrap_or(pdf))
    })).ok().flatten();
    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
    result.and_then(|bytes| env.byte_array_from_slice(&bytes).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

// The Android preview returns bounded text and the eligible paragraph indices.
#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativePreview(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    input: jni::objects::JByteArray,
    attachment_sha256: jni::objects::JString,
) -> jni::sys::jstring {
    let Ok(length) = env.get_array_length(&input) else { return std::ptr::null_mut() };
    if length <= 0 || length as usize > MAX_PACKAGE { return std::ptr::null_mut(); }
    let Ok(bytes) = env.convert_byte_array(&input) else { return std::ptr::null_mut() };
    let expected = if attachment_sha256.is_null() { None } else {
        let Ok(value) = env.get_string(&attachment_sha256) else { return std::ptr::null_mut() };
        Some(String::from(value))
    };
    let result = std::panic::catch_unwind(|| {
        let preview = match expected.as_deref() {
            Some(expected) => preview_verified_docx(&bytes, expected),
            None => preview_docx(&bytes),
        }.ok()?;
        if preview.paragraphs.len() > 4_000 ||
            preview.paragraphs.iter().map(String::len).sum::<usize>() > 512 * 1024 {
            return None;
        }
        serde_json::to_string(&preview).ok()
    }).ok().flatten();
    result.and_then(|json| env.new_string(json).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn package(body: &str, extra: Option<&str>) -> Vec<u8> {
        package_with_extra(body, extra.map(|name| (name, "x")))
    }

    fn package_with_extra(body: &str, extra: Option<(&str, &str)>) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        for (name, content) in [("[Content_Types].xml", "<Types/>"), ("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"/>"#), ("word/document.xml", body)] {
            writer.start_file(name, opts).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        if let Some((name, content)) = extra {
            writer.start_file(name, opts).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn body_keeps_unicode_empty_paragraphs_tabs_breaks_and_entities() {
        let xml = r#"<x:document xmlns:x="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><x:body><x:p><x:r><x:t xml:space="preserve"> 中文 &amp; A </x:t><x:tab/><x:t>B</x:t><x:br/><x:t>下一行</x:t></x:r></x:p><x:p/></x:body></x:document>"#;
        let preview = preview_docx(&package(xml, None)).unwrap();
        assert_eq!(preview.paragraphs, vec![" 中文 & A \tB\n下一行", ""]);
        assert!(!preview.text_only);
        assert!(preview.layout_html.contains("中文 &amp; A"));
    }

    #[test]
    fn print_geometry_page_breaks_and_feature_limits_survive_a_real_formatted_edit() {
        let doc = format!(r#"<w:document xmlns:w="{WORD_NS}" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><w:body>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>标题</w:t></w:r></w:p>
            <w:tbl><w:tblGrid><w:gridCol w:w="2600"/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>表格</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
            <w:p><w:r><w:br w:type="page"/><w:t>日本語</w:t><w:footnoteReference w:id="1"/></w:r></w:p>
            <w:p><m:oMath/><w:fldSimple w:instr="PAGE"/><w:r><w:pict/></w:r></w:p>
            <w:sectPr><w:headerReference/><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:left="1080" w:right="1080" w:top="900" w:bottom="900"/></w:sectPr>
            </w:body></w:document>"#);
        let original=package(&doc,None);
        let copy=create_formatted_copy(&original,&[ParagraphEdit { index:0,text:"标题更新".into() }]).unwrap();
        let p=preview_docx(&copy).unwrap();
        assert_eq!(p.layout_limits,["equation","field","footnote","header_footer","shape"]);
        for token in [r#"data-page-width="595.30""#, r#"data-page-height="841.90""#, r#"data-left="54.00""#, r#"data-top="45.00""#,
            r#"data-grid="2600""#,r#"class="page-break""#,"日本語","标题更新"] { assert!(p.layout_html.contains(token),"{token}"); }
        let fragment=p.layout_html.split_once("<body ").unwrap().1.split_once("</body>").unwrap().0;
        for event in EventReader::new(format!("<body {fragment}</body>").as_bytes()) {event.unwrap();}
    }

    #[test]
    fn word_layout_preserves_named_styles_runs_tables_and_escapes_document_text() {
        let body = format!(r#"<w:document xmlns:w="{WORD_NS}"><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/><w:jc w:val="center"/></w:pPr><w:r><w:t>标题 &lt;script&gt;</w:t></w:r><w:r><w:rPr><w:i/><w:color w:val="C00000"/></w:rPr><w:t>强调</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>表格</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"#);
        let styles = format!(r#"<w:styles xmlns:w="{WORD_NS}"><w:style w:styleId="Heading1"><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style></w:styles>"#);
        let preview = preview_docx(&package_with_extra(&body, Some(("word/styles.xml", &styles)))).unwrap();
        let html = preview.layout_html;
        for expected in ["font-weight:bold", "font-size:18.00pt", "text-align:center",
            "font-style:italic", "color:#C00000", "<table>", "colspan=\"2\"", "标题 &lt;script&gt;", "表格"] {
            assert!(html.contains(expected), "missing {expected}");
        }
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn word_outline_and_accessible_names_follow_visible_run_content() {
        let body = format!(r#"<w:document xmlns:w="{WORD_NS}"><w:body>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>标题 &amp; </w:t></w:r><w:del><w:r><w:delText>旧</w:delText></w:r></w:del><w:ins><w:r><w:t>&lt;A&gt;</w:t></w:r></w:ins></w:p>
            <w:p><w:pPr><w:pStyle w:val="Custom"/></w:pPr><w:r><w:t>Inherited</w:t></w:r></w:p>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/><w:outlineLvl w:val="9"/></w:pPr><w:r><w:t>Body</w:t></w:r></w:p>
            <w:p><w:pPr><w:outlineLvl w:val="8"/></w:pPr><w:r><w:t>Nine</w:t></w:r></w:p>
            <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:drawing/><w:t>Diagram</w:t></w:r></w:p>
            </w:body></w:document>"#);
        let styles = format!(r#"<w:styles xmlns:w="{WORD_NS}"><w:style w:styleId="Custom"><w:basedOn w:val="Base"/></w:style><w:style w:styleId="Base"><w:pPr><w:outlineLvl w:val="3"/></w:pPr></w:style></w:styles>"#);
        let doc = package_with_extra(&body, Some(("word/styles.xml", &styles)));
        let html = preview_docx(&doc).unwrap().layout_html;
        assert!(html.contains(r#"<h1 aria-label="标题 &amp; &lt;A&gt;""#));
        assert!(html.contains(r#"<h4 aria-label="Inherited""#));
        assert!(html.contains(r#"role="heading" aria-level="9" aria-label="Nine""#));
        assert!(!html.contains(r#"aria-label="Body""#));
        assert!(html.contains("<h2 style="));
        assert!(!html.contains(r#"aria-label="Diagram""#));
    }

    #[test]
    fn attachment_preview_rejects_replaced_bytes_and_missing_media_digest() {
        let body = |text: &str| format!(r#"<w:document xmlns:w="{WORD_NS}"><w:body><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:body></w:document>"#);
        let original = package(&body("Original"), None);
        let replaced = package(&body("Replaced"), None);
        let digest = format!("{:x}", Sha256::digest(&original));
        assert_eq!(preview_verified_docx(&original, &digest).unwrap().paragraphs, vec!["Original"]);
        assert_eq!(preview_verified_docx(&replaced, &digest), Err(WordError::Integrity));
        assert_eq!(preview_verified_docx(&original, ""), Err(WordError::Integrity));
    }

    #[test]
    fn external_relationships_fail_even_in_secondary_parts() {
        let body = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body/></w:document>"#;
        let external = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:link" Target="https://example.invalid/" TargetMode="External"/></Relationships>"#);
        let internal = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="media/image.png"/></Relationships>"#);
        for path in ["word/_rels/document.xml.rels", "word/_rels/header1.xml.rels"] {
            assert_eq!(preview_docx(&package_with_extra(body, Some((path, &external)))), Err(WordError::UnsafePart));
            assert!(preview_docx(&package_with_extra(body, Some((path, &internal)))).is_ok());
        }
        // Real bypass: an external URI without TargetMode was previously
        // accepted, as was an explicit Internal label on an absolute URL.
        for target in ["https://example.invalid/a", "//example.invalid/a",
                       "file:///tmp/a", "https%3a%2f%2fexample.invalid",
                       "%2f%2fexample.invalid/a", "media/%255cfile", "media/%00a",
                       "", " media/a", "media/%xx"] {
            for mode in ["", r#" TargetMode="Internal""#] {
                let rel = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="{target}"{mode}/></Relationships>"#);
                assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &rel)))), Err(WordError::UnsafePart), "{target}");
            }
        }
        for target in ["../customXml/item1.xml", "/word/media/image.png", "media/a%20b.png"] {
            let rel = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="{target}"/></Relationships>"#);
            assert!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &rel)))).is_ok(), "{target}");
        }
        let missing_target = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image"/></Relationships>"#);
        assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &missing_target)))), Err(WordError::UnsafePart));
        let malformed = external.replace("External", "external");
        assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &malformed)))), Err(WordError::UnsafePart));
    }

    #[test]
    fn pdf_pagination_never_drops_or_splits_lines_and_bounds_output() {
        let tops = [0, 18, 36, 59, 83, 105];
        assert_eq!(pdf_page_spans(&tops, 42, 3), None);
        assert_eq!(pdf_page_spans(&tops, 42, 4), Some(vec![(0,36),(36,59),(59,83),(83,105)]));
        assert_eq!(pdf_page_spans(&[0, 42, 84], 42, 2), Some(vec![(0,42),(42,84)]));
        assert_eq!(pdf_page_spans(&[0,43],42,2), None);
        assert_eq!(pdf_page_spans(&[0,18,18],42,2), None);
    }

    #[test]
    fn edited_text_copy_preserves_all_authored_text_and_rejects_invalid_input() {
        let authored = " 中文 & <A> \tB\n\n末尾😀\n";
        let copy = create_text_docx(authored).unwrap();
        let readback = preview_docx(&copy).unwrap();
        assert_eq!(readback.paragraphs.join("\n"), authored);
        let archive = zip::ZipArchive::new(Cursor::new(&copy)).unwrap();
        assert_eq!(archive.len(), 3);
        assert_eq!(preview_docx(&create_text_docx("").unwrap()).unwrap().paragraphs, vec![""]);
        assert_eq!(create_text_docx("bad\u{0}"), Err(WordError::Xml));
        assert_eq!(create_text_docx(&"\n".repeat(MAX_EDIT_PARAGRAPHS)), Err(WordError::Bounds));
        assert_eq!(create_text_docx(&"a".repeat(MAX_EDIT_BYTES + 1)), Err(WordError::Bounds));
    }

    #[test]
    fn formatted_copy_replaces_only_eligible_runs_and_keeps_all_other_package_parts() {
        let body = format!(concat!(
            r#"<x:document xmlns:x="{}"><x:body>"#,
            r#"<x:p><x:pPr><x:pStyle x:val="Heading1"/></x:pPr><x:r><x:rPr><x:b/></x:rPr><x:t>Title</x:t></x:r></x:p>"#,
            r#"<x:p/><x:tbl><x:tr><x:tc><x:p><x:r><x:t>表格</x:t></x:r></x:p></x:tc></x:tr></x:tbl>"#,
            r#"<x:p><x:r><x:t xml:space="preserve"> 保留 </x:t></x:r></x:p>"#,
            r#"<x:p><x:r><x:t>多</x:t></x:r><x:r><x:t>样式</x:t></x:r></x:p><x:sectPr/></x:body></x:document>"#
        ), WORD_NS);
        let styles = format!(r#"<w:styles xmlns:w="{WORD_NS}"><w:style w:type="paragraph" w:styleId="Heading1"><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style></w:styles>"#);
        let source = package_with_extra(&body, Some(("word/styles.xml", &styles)));
        let preview = preview_docx(&source).unwrap();
        assert_eq!(preview.editable_paragraphs, [0, 3]);
        assert!(preview.layout_html.contains("font-size:18.00pt"));
        let copy = create_formatted_copy(&source, &[
            ParagraphEdit { index: 3, text: "  留白  ".into() },
            ParagraphEdit { index: 0, text: "新标题 & <A> 😀".into() },
        ]).unwrap();
        let expected_doc = body.replace(">Title<", ">新标题 &amp; &lt;A&gt; 😀<").replace("> 保留 <", ">  留白  <");
        let mut original = zip::ZipArchive::new(Cursor::new(source)).unwrap();
        let mut updated = zip::ZipArchive::new(Cursor::new(copy)).unwrap();
        assert_eq!(updated.len(), original.len());
        for index in 0..original.len() {
            let mut old = original.by_index(index).unwrap();
            let mut new = updated.by_name(old.name()).unwrap();
            let mut old_bytes = Vec::new();
            let mut new_bytes = Vec::new();
            old.read_to_end(&mut old_bytes).unwrap();
            new.read_to_end(&mut new_bytes).unwrap();
            assert_eq!(new_bytes, if old.name() == "word/document.xml" { expected_doc.as_bytes() } else { &old_bytes });
        }
    }

    #[test]
    fn unsupported_layout_never_invalidates_a_byte_preserving_copy() {
        // Replay the invalid optional style part from the 3.0.3.1 regression.
        // The renderer must not claim fidelity, but the package-copy path
        // must preserve opaque parts and independently verify exact text.
        let body = format!(r#"<w:document xmlns:w="{WORD_NS}"><w:body><w:p><w:r><w:t>Original</w:t></w:r></w:p></w:body></w:document>"#);
        let source = package_with_extra(&body, Some(("word/styles.xml", "kept-styles")));
        assert!(preview_docx(&source).is_err());
        let copy = create_formatted_copy(&source, &[ParagraphEdit { index: 0, text: "Updated".into() }]).unwrap();
        let mut verified = open_docx(&copy).unwrap();
        assert_eq!(parse_body(&verified.document).unwrap().paragraphs, ["Updated"]);
        let mut bytes = Vec::new();
        verified.archive.by_name("word/styles.xml").unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"kept-styles");
    }

    #[test]
    fn formatted_copy_rejects_ambiguous_edits_and_signed_packages() {
        let body = format!(r#"<w:document xmlns:w="{WORD_NS}"><w:body><w:p><w:r><w:t>x</w:t></w:r></w:p></w:body></w:document>"#);
        let source = package(&body, None);
        for text in ["leading\tseparator", "line\nbreak", " leading space"] {
            let edit = ParagraphEdit { index: 0, text: text.into() };
            assert_eq!(create_formatted_copy(&source, &[edit]), Err(WordError::Unsupported));
        }
        assert_eq!(create_formatted_copy(&source, &[
            ParagraphEdit { index: 0, text: "first".into() },
            ParagraphEdit { index: 0, text: "second".into() },
        ]), Err(WordError::Unsupported));
        let signed = package_with_extra(&body, Some(("_xmlsignatures/sig1.xml", "signature")));
        assert!(preview_docx(&signed).unwrap().editable_paragraphs.is_empty());
        assert_eq!(create_formatted_copy(&signed, &[ParagraphEdit { index: 0, text: "new".into() }]), Err(WordError::Unsupported));
    }

    #[test]
    fn unsafe_package_and_missing_body_fail_closed() {
        let body = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body/></w:document>"#;
        for name in ["../outside", "word/vbaProject.bin", "word/embeddings/object.bin", "WORD/document.xml"] {
            assert_eq!(preview_docx(&package(body, Some(name))), Err(WordError::UnsafePart));
        }
        assert_eq!(preview_docx(&package("<!DOCTYPE document [<!ENTITY e 'x'>]><document/>", None)), Err(WordError::UnsafePart));
        assert!(preview_docx(&package("<document/>", None)).is_err());
    }
}
