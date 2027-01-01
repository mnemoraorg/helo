use api::adapters::gmail::extract::{
    decode_gmail_data, extract_attachments, extract_body_text, parse_from_header, strip_html_tags,
};
use api::adapters::gmail::types::{GmailBody, GmailPayload};

fn payload(mime_type: &str, data: Option<&str>, parts: Vec<GmailPayload>) -> GmailPayload {
    GmailPayload {
        mime_type: mime_type.to_string(),
        filename: None,
        headers: vec![],
        body: GmailBody {
            size: 0,
            data: data.map(|value| value.to_string()),
            attachment_id: None,
        },
        parts,
    }
}

fn base64url(text: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(text)
}

#[test]
fn decodes_base64url_with_and_without_padding() {
    let encoded = base64url("hello");
    assert_eq!(decode_gmail_data(&encoded), Some(b"hello".to_vec()));
    let with_padding = format!("{}==", encoded.trim_end_matches('='));
    assert_eq!(decode_gmail_data(&with_padding), Some(b"hello".to_vec()));
}

#[test]
fn extracts_plain_text_body_from_single_part_message() {
    let body = payload("text/plain", Some(&base64url("plain body")), vec![]);
    assert_eq!(extract_body_text(&body), Some("plain body".to_string()));
}

#[test]
fn prefers_plain_text_over_html_in_multipart() {
    let multipart = payload(
        "multipart/alternative",
        None,
        vec![
            payload("text/plain", Some(&base64url("plain version")), vec![]),
            payload("text/html", Some(&base64url("<b>html version</b>")), vec![]),
        ],
    );
    assert_eq!(
        extract_body_text(&multipart),
        Some("plain version".to_string())
    );
}

#[test]
fn decodes_html_entities_in_html_derived_body_text() {
    let multipart = payload(
        "multipart/alternative",
        None,
        vec![payload(
            "text/html",
            Some(&base64url("<p>we&#39;re <b>here</b> &amp; ready</p>")),
            vec![],
        )],
    );
    assert_eq!(
        extract_body_text(&multipart),
        Some("we're here & ready".to_string())
    );
}

#[test]
fn leaves_entity_like_sequences_in_plain_text_untouched() {
    let body = payload(
        "text/plain",
        Some(&base64url("literal &#39; stays")),
        vec![],
    );
    assert_eq!(
        extract_body_text(&body),
        Some("literal &#39; stays".to_string())
    );
}

#[test]
fn falls_back_to_stripped_html_when_no_plain_part() {
    let multipart = payload(
        "multipart/alternative",
        None,
        vec![payload(
            "text/html",
            Some(&base64url("<p>only <b>html</b></p>")),
            vec![],
        )],
    );
    assert_eq!(extract_body_text(&multipart), Some("only html".to_string()));
}

#[test]
fn finds_plain_text_in_nested_multipart() {
    let nested = payload(
        "multipart/mixed",
        None,
        vec![
            payload(
                "multipart/alternative",
                None,
                vec![payload("text/plain", Some(&base64url("deep body")), vec![])],
            ),
            payload("application/pdf", None, vec![]),
        ],
    );
    assert_eq!(extract_body_text(&nested), Some("deep body".to_string()));
}

#[test]
fn strips_html_tags_and_script_content() {
    assert_eq!(strip_html_tags("<p>hello</p>"), "hello");
    assert_eq!(strip_html_tags("<b>bold</b> text"), "bold text");
    assert_eq!(
        strip_html_tags("<style>body { color: red }</style><p>visible</p>"),
        "visible"
    );
    assert_eq!(strip_html_tags("<script>alert(1)</script>real"), "real");
}

#[test]
fn parses_from_header_variants() {
    assert_eq!(
        parse_from_header("Jane Doe <jane@example.com>"),
        ("jane@example.com".to_string(), Some("Jane Doe".to_string()))
    );
    assert_eq!(
        parse_from_header("\"Quoted Name\" <q@example.com>"),
        ("q@example.com".to_string(), Some("Quoted Name".to_string()))
    );
    assert_eq!(
        parse_from_header("bare@example.com"),
        ("bare@example.com".to_string(), None)
    );
}

#[test]
fn collects_attachments_from_parts() {
    let mut attachment_part = payload("image/png", None, vec![]);
    attachment_part.filename = Some("screenshot.png".to_string());
    attachment_part.body.attachment_id = Some("att-1".to_string());
    attachment_part.body.size = 1234;

    let message = payload(
        "multipart/mixed",
        None,
        vec![
            payload("text/plain", Some(&base64url("see attached")), vec![]),
            attachment_part,
        ],
    );
    let attachments = extract_attachments(&message);
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].filename, "screenshot.png");
    assert_eq!(attachments[0].mime_type, "image/png");
    assert_eq!(attachments[0].size_bytes, 1234);
}
