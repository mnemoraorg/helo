use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use html_escape::decode_html_entities as decode_entities;

use crate::adapters::gmail::types::GmailPayload;

#[derive(Debug, Clone, PartialEq)]
pub struct AttachmentRef {
    pub gmail_attachment_id: String,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
}

pub fn header<'a>(payload: &'a GmailPayload, name: &str) -> Option<&'a str> {
    payload
        .headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case(name))
        .map(|header| header.value.as_str())
}

pub fn decode_gmail_data(data: &str) -> Option<Vec<u8>> {
    let trimmed: String = data
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=')
        .collect();
    URL_SAFE_NO_PAD.decode(trimmed).ok()
}

pub fn extract_body_text(payload: &GmailPayload) -> Option<String> {
    if let Some(text) = find_body(payload, "text/plain") {
        return Some(text);
    }
    find_body(payload, "text/html").map(|html| decode_html_entities(&strip_html_tags(&html)))
}

fn find_body(payload: &GmailPayload, mime_type: &str) -> Option<String> {
    if payload.mime_type.eq_ignore_ascii_case(mime_type)
        && let Some(data) = &payload.body.data
        && let Some(bytes) = decode_gmail_data(data)
        && let Ok(text) = String::from_utf8(bytes)
    {
        return Some(text);
    }
    payload
        .parts
        .iter()
        .find_map(|part| find_body(part, mime_type))
}

pub fn extract_attachments(payload: &GmailPayload) -> Vec<AttachmentRef> {
    let mut attachments = Vec::new();
    collect_attachments(payload, &mut attachments);
    attachments
}

fn collect_attachments(payload: &GmailPayload, attachments: &mut Vec<AttachmentRef>) {
    let is_attachment = payload
        .filename
        .as_ref()
        .is_some_and(|filename| !filename.is_empty())
        && payload.body.attachment_id.is_some();
    if is_attachment {
        attachments.push(AttachmentRef {
            gmail_attachment_id: payload.body.attachment_id.clone().unwrap_or_default(),
            filename: payload.filename.clone().unwrap_or_default(),
            mime_type: payload.mime_type.clone(),
            size_bytes: payload.body.size as i64,
        });
    }
    for part in &payload.parts {
        collect_attachments(part, attachments);
    }
}

pub fn parse_from_header(value: &str) -> (String, Option<String>) {
    let trimmed = value.trim();
    if let Some(start) = trimmed.rfind('<')
        && let Some(end) = trimmed.rfind('>')
        && end > start
    {
        let address = trimmed[start + 1..end].trim().to_string();
        let name = trimmed[..start].trim().trim_matches('"').trim().to_string();
        let name = if name.is_empty() { None } else { Some(name) };
        return (address, name);
    }
    (trimmed.to_string(), None)
}

/// Decode HTML entities (`&#39;`, `&amp;`, ...) in text derived from HTML
/// bodies. Plain-text bodies must never pass through here: an entity-looking
/// sequence in a plain-text body is literal text the sender wrote on purpose.
pub fn decode_html_entities(text: &str) -> String {
    decode_entities(text).into_owned()
}

pub fn strip_html_tags(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut chars = html.chars().peekable();
    let mut in_tag = false;
    let mut skip_depth = 0usize;
    let mut tag_buffer = String::new();

    for ch in chars.by_ref() {
        if in_tag {
            tag_buffer.push(ch);
            if ch == '>' {
                let tag = tag_buffer.to_ascii_lowercase();
                let tag_name = tag
                    .trim_start_matches('<')
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '>')
                    .next()
                    .unwrap_or("");
                if tag_name == "script" || tag_name == "style" {
                    if tag.starts_with("</") {
                        skip_depth = skip_depth.saturating_sub(1);
                    } else if !tag.ends_with("/>") {
                        skip_depth += 1;
                    }
                }
                if !in_skipping(skip_depth, &tag) && tag_name == "br" {
                    output.push('\n');
                }
                in_tag = false;
                tag_buffer.clear();
            }
            continue;
        }
        if skip_depth > 0 {
            if ch == '<' {
                in_tag = true;
                tag_buffer.clear();
                tag_buffer.push(ch);
            }
            continue;
        }
        if ch == '<' {
            in_tag = true;
            tag_buffer.clear();
            tag_buffer.push(ch);
        } else {
            output.push(ch);
        }
    }
    output
}

fn in_skipping(skip_depth: usize, _tag: &str) -> bool {
    skip_depth > 0
}
