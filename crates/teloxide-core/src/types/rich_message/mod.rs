use std::ops::Range;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::types::{FileId, MessageEntity, MessageEntityKind, User};

mod blocks;
mod button;
mod input;
mod input_blocks;
mod text;

pub use self::{blocks::*, button::*, input::*, input_blocks::*, text::*};

/// An incoming [rich formatted message](https://core.telegram.org/bots/api#richmessage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessage {
    /// Bot API block objects in message order. The original JSON is retained,
    /// including fields and block types unknown to this version of the library.
    #[cfg_attr(test, schemars(with = "Vec<RichBlock>"))]
    pub blocks: Vec<Value>,
    /// Whether the message should be shown right-to-left.
    pub is_rtl: Option<bool>,
}

impl RichMessage {
    /// Decodes [`Self::blocks`] into strongly-typed [`RichBlock`] values.
    ///
    /// Fails as a whole (`Err`) if any block or nested rich node is unknown to
    /// this library version or fails to decode, while [`Self::blocks`] always
    /// retains the original raw JSON.
    pub fn blocks_typed(&self) -> Result<Vec<RichBlock>, serde_json::Error> {
        self.blocks.iter().map(RichBlock::deserialize).collect()
    }

    /// Extracts readable text, link and user entities, mentions, and file
    /// references from the rich content. The original blocks remain available
    /// in [`Self::blocks`] for consumers that need the full formatting.
    #[must_use]
    pub fn project(&self) -> RichMessageContent {
        let mut projection = Projection::default();
        projection.blocks(&self.blocks);
        // Preserve a sender-supplied newline that may be part of an entity.
        if projection.trailing_separator {
            projection.content.text.pop();
        }
        projection.content
    }

    /// Extracts readable text, link and user entities, and mentions from a
    /// list of rich text values (such as [`TextQuote::rich_texts`]), joining
    /// separate quoted texts with line feeds (`\n`).
    ///
    /// Inline formatting within a single quoted text is represented as a
    /// nested JSON array ([`RichText::Sequence`]).
    ///
    /// [`TextQuote::rich_texts`]: crate::types::TextQuote::rich_texts
    #[must_use]
    pub fn project_rich_texts(texts: &[Value]) -> RichMessageContent {
        let mut projection = Projection::default();
        for (idx, text) in texts.iter().enumerate() {
            if idx > 0 {
                projection.push_text("\n");
            }
            projection.inline(text);
        }
        projection.content
    }

    /// Extracts readable text, link and user entities, and mentions from inline
    /// rich text fragments of a single line, without inserting line breaks
    /// between elements.
    ///
    /// For a list of separate rich text blocks (such as
    /// [`TextQuote::rich_texts`]), use [`Self::project_rich_texts`] or
    /// [`TextQuote::project_rich_texts`].
    ///
    /// [`TextQuote::rich_texts`]: crate::types::TextQuote::rich_texts
    /// [`TextQuote::project_rich_texts`]: crate::types::TextQuote::project_rich_texts
    #[must_use]
    pub fn project_inline(fragments: &[Value]) -> RichMessageContent {
        let mut projection = Projection::default();
        for fragment in fragments {
            projection.inline(fragment);
        }
        projection.content
    }
}

/// Text and file references extracted from a [`RichMessage`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RichMessageContent {
    /// Text in reading order, with line breaks between blocks.
    pub text: String,
    /// Links and user mentions with UTF-16 offsets into [`Self::text`].
    pub entities: Vec<MessageEntity>,
    /// Username mentions whose display text can differ from the actual target.
    pub mentions: Vec<RichMention>,
    /// File references in block order, including files inside nested blocks.
    pub media: Vec<RichMedia>,
}

impl RichMessageContent {
    /// Returns the users mentioned by ID in the projected rich content.
    pub fn mentioned_users(&self) -> impl Iterator<Item = &User> {
        crate::util::mentioned_users_from_entities(&self.entities)
    }
}

/// A rich-text mention that links to a username.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichMention {
    /// Target username without a leading `@`.
    pub username: String,
    /// UTF-8 byte range of the displayed mention in the projected text.
    pub range: Range<usize>,
}

/// A file reference extracted from a rich block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichMedia {
    pub file_id: FileId,
    /// Nonempty MIME type supplied by Telegram, when available.
    pub mime_type: Option<String>,
    pub file_name: Option<String>,
    pub kind: RichMediaKind,
}

/// The kind of rich block that supplied a file reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichMediaKind {
    Photo,
    Animation,
    Video,
    Audio,
    VoiceNote,
    Document,
}

#[derive(Default)]
struct Projection {
    content: RichMessageContent,
    utf16_len: usize,
    trailing_separator: bool,
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

impl Projection {
    fn blocks(&mut self, blocks: &[Value]) {
        for block in blocks {
            match block["type"].as_str().unwrap_or_default() {
                "list" => {
                    for item in items(&block["items"]) {
                        self.line(&item["label"]);
                        self.blocks(items(&item["blocks"]));
                    }
                }
                "table" => {
                    self.line(&block["caption"]);
                    for row in items(&block["cells"]) {
                        let mut row_has_cell = false;
                        for cell in items(row) {
                            let cell_text = &cell["text"];
                            if cell_text.is_null() {
                                continue;
                            }
                            if row_has_cell {
                                self.push_text(" | ");
                            }
                            self.inline(cell_text);
                            row_has_cell = true;
                        }
                        if row_has_cell {
                            self.line_break();
                        }
                    }
                }
                "buttons" => {
                    for button in items(&block["buttons"]) {
                        self.link(&button["text"], &button["url"]);
                        self.line_break();
                    }
                }
                kind => {
                    let nested_blocks = items(&block["blocks"]);
                    // Bot API 10.5 emits both `blocks` and legacy `text` for
                    // single-paragraph `expandable_blockquote`; prefer `blocks`
                    // when non-empty to avoid duplicating the quote text.
                    if kind != "expandable_blockquote" || nested_blocks.is_empty() {
                        self.line(&block["text"]);
                    }
                    self.line(&block["expression"]);
                    self.line(&block["summary"]);
                    self.collect_media(block, kind);
                    self.blocks(nested_blocks);
                    self.line(&block["caption"]["text"]);
                    self.line(&block["caption"]["credit"]);
                    self.line(&block["credit"]);
                }
            }
        }
    }

    fn collect_media(&mut self, block: &Value, block_kind: &str) {
        let (file, kind) = match block_kind {
            "photo" => {
                let Some(photo) = items(&block["photo"])
                    .iter()
                    .filter(|photo| file_id(photo).is_some())
                    .max_by_key(|photo| {
                        let width = photo["width"].as_u64().unwrap_or_default();
                        let height = photo["height"].as_u64().unwrap_or_default();
                        width.saturating_mul(height)
                    })
                else {
                    return;
                };
                (photo, RichMediaKind::Photo)
            }
            "animation" => (&block["animation"], RichMediaKind::Animation),
            "video" => (&block["video"], RichMediaKind::Video),
            "audio" => (&block["audio"], RichMediaKind::Audio),
            "voice_note" => (&block["voice_note"], RichMediaKind::VoiceNote),
            "document" => (&block["document"], RichMediaKind::Document),
            _ => return,
        };
        if let Some(id) = file_id(file) {
            self.content.media.push(RichMedia {
                file_id: FileId(id.to_owned()),
                mime_type: file["mime_type"]
                    .as_str()
                    .filter(|mime| !mime.trim().is_empty())
                    .map(str::to_owned),
                file_name: file["file_name"].as_str().map(str::to_owned),
                kind,
            });
        }
    }

    fn line(&mut self, value: &Value) {
        self.inline(value);
        self.line_break();
    }

    fn line_break(&mut self) {
        if !self.content.text.is_empty() && !self.content.text.ends_with('\n') {
            self.content.text.push('\n');
            self.utf16_len += 1;
            self.trailing_separator = true;
        }
    }

    fn push_text(&mut self, text: &str) {
        if !text.is_empty() {
            self.content.text.push_str(text);
            self.utf16_len += text.encode_utf16().count();
            self.trailing_separator = false;
        }
    }

    fn inline(&mut self, value: &Value) {
        match value {
            Value::String(text) => self.push_text(text),
            Value::Array(children) => {
                for child in children {
                    self.inline(child);
                }
            }
            Value::Object(_) => self.inline_object(value),
            _ => {}
        }
    }

    fn inline_object(&mut self, value: &Value) {
        match value["type"].as_str().unwrap_or_default() {
            "url" => self.link(&value["text"], &value["url"]),
            "button" => self.link(&value["button"]["text"], &value["button"]["url"]),
            "mention" => {
                let start = self.content.text.len();
                self.inline(&value["text"]);
                if let Some(username) = value["username"].as_str() {
                    let username = username.trim_start_matches('@');
                    if !username.is_empty() && self.content.text.len() > start {
                        self.content.mentions.push(RichMention {
                            username: username.to_owned(),
                            range: start..self.content.text.len(),
                        });
                    }
                }
            }
            "text_mention" => {
                let start = self.utf16_len;
                self.inline(&value["text"]);
                if let Ok(user) = User::deserialize(&value["user"]) {
                    self.entity(start, MessageEntityKind::TextMention { user });
                }
            }
            "custom_emoji" => self.inline(&value["alternative_text"]),
            "mathematical_expression" => self.inline(&value["expression"]),
            _ => self.inline(&value["text"]),
        }
    }

    fn link(&mut self, text: &Value, url: &Value) {
        let start = self.utf16_len;
        self.inline(text);
        if let Some(url) = url.as_str().and_then(|url| Url::parse(url).ok()) {
            self.entity(start, MessageEntityKind::TextLink { url });
        }
    }

    fn entity(&mut self, start: usize, kind: MessageEntityKind) {
        if self.utf16_len > start {
            self.content.entities.push(MessageEntity::new(kind, start, self.utf16_len - start));
        }
    }
}

fn file_id(file: &Value) -> Option<&str> {
    file["file_id"].as_str().filter(|id| !id.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::types::{ExternalReplyInfoKind, MessageEntityRef, MessageId, Update, UpdateKind};

    #[test]
    fn rich_reply_is_decoded_by_the_standard_update_type() {
        let rich = json!({"is_rtl": true, "blocks": [
            {"type": "slideshow", "blocks": [
                {"type": "photo", "photo": [
                    {"file_id": "large", "width": 640, "height": 480},
                    {"file_id": "small", "width": 160, "height": 120}
                ]},
                {"type": "video", "video": {"file_id": "video", "mime_type": "video/webm"}}
            ], "caption": {"text": "Album"}},
            {"type": "future_block", "future_field": {"kept": true}},
            {"type": "paragraph", "text": {
                "type": "text_mention", "text": "Reader",
                "user": {"id": 8, "is_bot": false, "first_name": "Reader"}
            }}
        ]});
        let raw = json!({"update_id": 1, "message": {
            "message_id": 2, "date": 1700000000, "chat": {"id": -1, "type": "group", "title": "Test"},
            "text": "/q", "reply_to_message": {
                "message_id": 1, "date": 1700000000,
                "chat": {"id": -1, "type": "group", "title": "Test"},
                "from": {"id": 7, "is_bot": false, "first_name": "Sender"},
                "rich_message": rich
            }
        }});
        let update: Update = serde_json::from_str(&raw.to_string()).unwrap();
        let UpdateKind::Message(message) = update.kind else { panic!("expected a message") };
        assert_eq!(message.text(), Some("/q"));
        let reply = message.reply_to_message().unwrap();
        assert_eq!(reply.id, MessageId(1));
        assert_eq!(reply.from.as_ref().unwrap().id.0, 7);
        let content = reply.rich_message().unwrap();
        assert_eq!(serde_json::to_value(content).unwrap(), rich);
        let projected = content.project();
        assert_eq!(projected.text, "Album\nReader");
        let [photo, video] = projected.media.as_slice() else { panic!("expected two files") };
        assert_eq!(photo.file_id.0, "large");
        assert_eq!(photo.mime_type, None);
        assert_eq!(video.file_id.0, "video");
        assert_eq!(video.mime_type.as_deref(), Some("video/webm"));
        assert_eq!(projected.mentioned_users().map(|user| user.id.0).collect::<Vec<_>>(), [8]);
    }

    #[test]
    fn projection_preserves_mentions_and_utf16_entity_ranges() {
        let rich: RichMessage = serde_json::from_value(json!({"blocks": [
            {"type": "paragraph", "text": {"type": "mention", "text": "🧭", "username": "@map"}},
            {"type": "table", "cells": [[
                {"text": "a"},
                {"text": {"type": "url", "text": "界🚀\n", "url": "https://example.org/"}}
            ]]}
        ]}))
        .unwrap();
        let content = rich.project();
        assert_eq!(content.text, "🧭\na | 界🚀\n");
        assert_eq!(content.mentions, [RichMention { username: "map".into(), range: 0..4 }]);
        assert_eq!(content.entities[0].offset, 7);
        assert_eq!(content.entities[0].length, 4);
        assert_eq!(MessageEntityRef::parse(&content.text, &content.entities)[0].text(), "界🚀\n");
    }

    #[test]
    fn external_reply_without_media_keeps_the_message_and_rich_quote() {
        let rich_texts = json!([["Quoted ", {"type": "bold", "text": "rich text"}]]);
        let mut raw = json!({"update_id": 1, "message": {
            "message_id": 2, "date": 1700000000, "chat": {"id": 42, "type": "private"},
            "text": "/q", "quote": {"text": "", "position": 0, "rich_texts": rich_texts},
            "external_reply": {
                "origin": {
                    "type": "user", "date": 1700000000,
                    "sender_user": {"id": 7, "is_bot": false, "first_name": "Sender"}
                }
            }
        }});
        let update: Update = serde_json::from_str(&raw.to_string()).unwrap();
        let UpdateKind::Message(message) = update.kind else { panic!("expected a message") };
        assert_eq!(message.text(), Some("/q"));
        let reply = message.external_reply().unwrap();
        assert_eq!(reply.message_id, None);
        assert_eq!(reply.kind, None);
        assert!(serde_json::to_value(reply).unwrap().get("kind").is_none());
        let quote = message.quote().unwrap();
        assert_eq!(serde_json::to_value(quote).unwrap()["rich_texts"], rich_texts);
        let projected_quote = quote.project_rich_texts().unwrap();
        assert_eq!(projected_quote.text, "Quoted rich text");

        let channel = json!({"id": -1000000000002_i64, "type": "channel", "title": "Channel"});
        raw["message"]["external_reply"] = json!({
            "origin": {"type": "channel", "date": 1700000000, "message_id": 1, "chat": channel},
            "message_id": 1, "chat": channel
        });
        let body = raw["message"].as_object_mut().unwrap();
        body.remove("text");
        body.insert(
            "rich_message".to_owned(),
            json!({"blocks": [{"type": "paragraph", "text": "Rich reply"}]}),
        );
        let update: Update = serde_json::from_str(&raw.to_string()).unwrap();
        let UpdateKind::Message(message) = update.kind else { panic!("expected a message") };
        assert_eq!(message.rich_message().unwrap().project().text, "Rich reply");
        assert_eq!(message.external_reply().unwrap().message_id, Some(MessageId(1)));

        raw["message"]["external_reply"]["photo"] = json!([
            {"file_id": "photo", "file_unique_id": "unique", "width": 320, "height": 240}
        ]);
        let update: Update = serde_json::from_str(&raw.to_string()).unwrap();
        let UpdateKind::Message(message) = update.kind else { panic!("expected a message") };
        let reply = message.external_reply().unwrap();
        assert!(matches!(
            &reply.kind, Some(ExternalReplyInfoKind::Photo(sizes)) if sizes[0].file.id.0 == "photo"
        ));
        assert_eq!(serde_json::to_value(reply).unwrap()["photo"][0]["file_id"], "photo");
    }

    #[test]
    fn bot_api_10_1_typed_rich_text_blocks_and_input_roundtrip() {
        let user = json!({"id": 42, "is_bot": false, "first_name": "Ada"});
        let text_nodes = json!([
            "plain ",
            [
                {"type": "bold", "text": "b"},
                {"type": "italic", "text": "i"},
                {"type": "underline", "text": "u"},
                {"type": "strikethrough", "text": "s"},
                {"type": "spoiler", "text": "sp"},
                {"type": "date_time", "text": "today", "unix_time": 1700000000, "date_time_format": "D"},
                {"type": "text_mention", "text": "Ada", "user": user},
                {"type": "subscript", "text": "2"},
                {"type": "superscript", "text": "3"},
                {"type": "marked", "text": "hl"},
                {"type": "code", "text": "x()"},
                {"type": "custom_emoji", "custom_emoji_id": "ce-1", "alternative_text": "🚀"},
                {"type": "mathematical_expression", "expression": "E=mc^2"},
                {"type": "url", "text": "site", "url": "https://example.org/"},
                {"type": "email_address", "text": "mail", "email_address": "a@example.org"},
                {"type": "phone_number", "text": "tel", "phone_number": "+15551234"},
                {"type": "bank_card_number", "text": "card", "bank_card_number": "4111111111111111"},
                {"type": "ton_address", "text": "wallet", "address": "UQD1234567890"},
                {"type": "mention", "text": "@ada", "username": "ada"},
                {"type": "hashtag", "text": "#rust", "hashtag": "#rust"},
                {"type": "cashtag", "text": "$TON", "cashtag": "$TON"},
                {"type": "bot_command", "text": "/start", "bot_command": "/start"},
                {"type": "anchor", "name": "sec1"},
                {"type": "anchor_link", "text": "go sec1", "anchor_name": "sec1"},
                {"type": "reference", "text": "ref1", "name": "r1"},
                {"type": "reference_link", "text": "see ref1", "reference_name": "r1"}
            ]
        ]);
        let rich_text: RichText = serde_json::from_value(text_nodes.clone()).unwrap();
        assert_eq!(serde_json::to_value(&rich_text).unwrap(), text_nodes);

        let all_blocks = json!([
            {"type": "paragraph", "text": rich_text},
            {"type": "heading", "text": "Title", "size": 1},
            {"type": "pre", "text": "fn main() {}", "language": "rust"},
            {"type": "footer", "text": "Endnote"},
            {"type": "divider"},
            {"type": "mathematical_expression", "expression": "a^2+b^2=c^2"},
            {"type": "anchor", "name": "top"},
            {"type": "list", "items": [{
                "label": "a.",
                "blocks": [{"type": "paragraph", "text": "item"}],
                "has_checkbox": true,
                "is_checked": true,
                "value": 1,
                "type": "a"
            }]},
            {"type": "blockquote", "blocks": [{"type": "paragraph", "text": "quote"}], "credit": "Source"},
            {"type": "pullquote", "text": "Highlighted quote", "credit": "Editor"},
            {"type": "collage", "blocks": [{"type": "photo", "photo": [{"file_id": "p1", "file_unique_id": "pu1", "width": 100, "height": 100, "file_size": 1024}]}]},
            {"type": "slideshow", "blocks": [{"type": "photo", "photo": [{"file_id": "p2", "file_unique_id": "pu2", "width": 100, "height": 100, "file_size": 1024}], "has_spoiler": true}], "caption": {"text": "Slides", "credit": "Author"}},
            {"type": "table", "cells": [[{"text": "H", "is_header": true, "colspan": 2, "rowspan": 1, "align": "center", "valign": "middle"}]], "is_bordered": true, "is_striped": true, "caption": "Data"},
            {"type": "details", "summary": "More", "blocks": [{"type": "paragraph", "text": "Hidden"}], "is_open": true},
            {"type": "map", "location": {"latitude": 1.5, "longitude": 2.5}, "zoom": 12, "width": 400, "height": 300},
            {"type": "animation", "animation": {"file_id": "a1", "file_unique_id": "au1", "width": 64, "height": 64, "duration": 1, "file_size": 1024}},
            {"type": "audio", "audio": {"file_id": "aud1", "file_unique_id": "audu1", "duration": 5, "file_size": 1024}},
            {"type": "photo", "photo": [{"file_id": "p3", "file_unique_id": "pu3", "width": 100, "height": 100, "file_size": 1024}]},
            {"type": "video", "video": {"file_id": "v1", "file_unique_id": "vu1", "width": 128, "height": 128, "duration": 4, "file_size": 1024}},
            {"type": "voice_note", "voice_note": {"file_id": "vn1", "file_unique_id": "vnu1", "duration": 2, "file_size": 1024}},
            {"type": "thinking", "text": "Thinking..."}
        ]);

        let rich_msg: RichMessage =
            serde_json::from_value(json!({"blocks": all_blocks, "is_rtl": false})).unwrap();
        let typed = rich_msg.blocks_typed().unwrap();
        assert_eq!(typed.len(), 21);
        assert_eq!(serde_json::to_value(&typed).unwrap(), all_blocks);

        let unknown_align: RichBlockTableCell = serde_json::from_value(json!({
            "text": "Cell",
            "align": "justify",
            "valign": "baseline"
        }))
        .unwrap();
        assert_eq!(unknown_align.align, RichBlockTableCellAlign::Unknown);
        assert_eq!(unknown_align.valign, RichBlockTableCellValign::Unknown);

        let input = InputRichMessage::html("<b>Hi</b>").is_rtl(true).skip_entity_detection(true);
        let input_content = crate::types::InputMessageContent::RichMessage(
            InputRichMessageContent::new(input.clone()),
        );
        let serialized_content = serde_json::to_value(&input_content).unwrap();
        assert_eq!(serialized_content["rich_message"]["html"], "<b>Hi</b>");
        assert_eq!(serialized_content["rich_message"]["is_rtl"], true);
        assert_eq!(serialized_content["rich_message"]["skip_entity_detection"], true);
        let deserialized_content: crate::types::InputMessageContent =
            serde_json::from_value(serialized_content.clone()).unwrap();
        assert_eq!(deserialized_content, input_content);
        assert_eq!(serde_json::to_value(&deserialized_content).unwrap(), serialized_content);
    }

    #[test]
    fn input_rich_message_rejects_empty_and_ambiguous_sources() {
        assert!(serde_json::from_value::<InputRichMessage>(json!({})).is_err());
        assert!(serde_json::from_value::<InputRichMessage>(json!({
            "html": "<b>a</b>",
            "markdown": "**a**"
        }))
        .is_err());

        let empty = InputRichMessage {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        };
        assert!(empty.validate().is_err());
        assert!(serde_json::to_value(&empty).is_ok());

        let both = InputRichMessage {
            blocks: None,
            html: Some("<b>a</b>".to_owned()),
            markdown: Some("**a**".to_owned()),
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        };
        assert!(both.validate().is_err());
        assert!(serde_json::to_value(&both).is_ok());

        assert!(InputRichMessage::html("<b>a</b>").validate().is_ok());
    }

    #[test]
    fn update_with_unknown_child_in_known_block_retains_raw_json_while_blocks_typed_errors() {
        let raw_rich = json!({
            "blocks": [{
                "type": "blockquote",
                "blocks": [
                    {"type": "paragraph", "text": "Hello"},
                    {"type": "future_widget", "data": 123}
                ]
            }]
        });
        let raw_update = json!({
            "update_id": 99,
            "message": {
                "message_id": 12,
                "date": 1700000000,
                "chat": {"id": 42, "type": "private"},
                "rich_message": raw_rich
            }
        });
        let update: crate::types::Update = serde_json::from_value(raw_update).unwrap();
        let crate::types::UpdateKind::Message(message) = update.kind else {
            panic!("expected a message")
        };
        let rich = message.rich_message().unwrap();
        assert_eq!(serde_json::to_value(rich).unwrap(), raw_rich);
        assert!(rich.blocks_typed().is_err());
    }

    #[test]
    fn bot_api_10_2_input_blocks_and_media_roundtrip_and_validation() {
        let input_blocks_json = json!([
            {"type": "paragraph", "text": ["hi ", {"type": "bold", "text": "world"}]},
            {"type": "heading", "text": "H1", "size": 1},
            {"type": "pre", "text": "let x = 1;", "language": "rust"},
            {"type": "footer", "text": "Foot"},
            {"type": "divider"},
            {"type": "mathematical_expression", "expression": "x^2"},
            {"type": "anchor", "name": "top"},
            {"type": "list", "items": [{
                "blocks": [{"type": "paragraph", "text": "item"}],
                "has_checkbox": true,
                "is_checked": true,
                "value": 1,
                "type": "1"
            }]},
            {"type": "blockquote", "blocks": [{"type": "paragraph", "text": "q"}], "credit": "C"},
            {"type": "pullquote", "text": "pull", "credit": "Ed"},
            {"type": "collage", "blocks": [{"type": "photo", "photo": {"type": "photo", "media": "p1"}}]},
            {"type": "slideshow", "blocks": [{"type": "photo", "photo": {"type": "photo", "media": "p2"}}], "caption": {"text": "Slides"}},
            {"type": "table", "cells": [[{"text": "H", "is_header": true, "align": "center", "valign": "middle"}]], "is_bordered": true, "is_striped": true, "caption": "Cap"},
            {"type": "details", "summary": "More", "blocks": [{"type": "paragraph", "text": "Hidden"}], "is_open": true},
            {"type": "map", "location": {"latitude": 1.5, "longitude": 2.5}, "zoom": 10, "width": 400, "height": 300},
            {"type": "animation", "animation": {"type": "animation", "media": "anim-1"}},
            {"type": "audio", "audio": {"type": "audio", "media": "aud-1"}},
            {"type": "photo", "photo": {"type": "photo", "media": "ph-1"}},
            {"type": "video", "video": {"type": "video", "media": "vid-1"}},
            {"type": "voice_note", "voice_note": {"type": "voice_note", "media": "vn-1"}},
            {"type": "thinking", "text": "Thinking..."}
        ]);

        let blocks: Vec<InputRichBlock> =
            serde_json::from_value(input_blocks_json.clone()).unwrap();
        assert_eq!(blocks.len(), 21);
        let msg_from_blocks = InputRichMessage::blocks(blocks).is_rtl(true);
        assert!(msg_from_blocks.validate().is_ok());
        let serialized_blocks_msg = serde_json::to_value(&msg_from_blocks).unwrap();
        assert_eq!(serialized_blocks_msg["blocks"], input_blocks_json);
        assert_eq!(
            serde_json::from_value::<InputRichMessage>(serialized_blocks_msg).unwrap(),
            msg_from_blocks
        );

        // Missing or mismatched inner `type` tag in rich media input blocks must fail.
        for bad_media_block in [
            json!({"type": "animation", "animation": {"media": "anim-1"}}),
            json!({"type": "audio", "audio": {"media": "aud-1"}}),
            json!({"type": "photo", "photo": {"media": "ph-1"}}),
            json!({"type": "video", "video": {"media": "vid-1"}}),
            json!({"type": "voice_note", "voice_note": {"media": "vn-1"}}),
            json!({"type": "photo", "photo": {"type": "video", "media": "ph-1"}}),
        ] {
            assert!(serde_json::from_value::<InputRichBlock>(bad_media_block).is_err());
        }

        // Table cells default align/valign when omitted (10.2 parser parity).
        let body_cell: RichBlockTableCell = serde_json::from_value(json!({"text": "A"})).unwrap();
        assert_eq!(body_cell.align, RichBlockTableCellAlign::Left);
        assert_eq!(body_cell.valign, RichBlockTableCellValign::Middle);
        let header_cell: RichBlockTableCell =
            serde_json::from_value(json!({"text": "H", "is_header": true})).unwrap();
        assert_eq!(header_cell.align, RichBlockTableCellAlign::Center);
        assert_eq!(header_cell.valign, RichBlockTableCellValign::Middle);

        let media_msg = InputRichMessage::markdown("Listen ![voice](tg://audio?id=a1)")
            .media([
                InputRichMessageMedia::new(
                    "a1",
                    crate::types::InputMediaAudio::new(crate::types::InputFile::file_id(
                        "aud-id".into(),
                    )),
                ),
                InputRichMessageMedia::new(
                    "v1",
                    crate::types::InputMediaVoiceNote::new(crate::types::InputFile::file_id(
                        "vn-id".into(),
                    )),
                ),
            ])
            .skip_entity_detection(true);
        let media_json = serde_json::to_value(&media_msg).unwrap();
        assert_eq!(media_json["media"][0]["media"]["type"], "audio");
        assert_eq!(media_json["media"][1]["media"]["type"], "voice_note");
        assert_eq!(serde_json::from_value::<InputRichMessage>(media_json).unwrap(), media_msg);

        // Exactly one of html, markdown, or blocks must be present.
        for bad in [
            json!({"html": "a", "blocks": [{"type": "divider"}]}),
            json!({"markdown": "a", "blocks": [{"type": "divider"}]}),
            json!({"html": "a", "markdown": "b", "blocks": [{"type": "divider"}]}),
        ] {
            assert!(serde_json::from_value::<InputRichMessage>(bad).is_err());
        }
        let html_and_blocks = InputRichMessage {
            blocks: Some(vec![InputRichBlock::Divider(InputRichBlockDivider {})]),
            html: Some("<b>x</b>".to_owned()),
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        };
        assert!(html_and_blocks.validate().is_err());
        assert!(serde_json::to_value(&html_and_blocks).is_ok());
    }

    #[test]
    fn bot_api_10_3_buttons_blocks_and_is_compact_roundtrip_and_projection() {
        use crate::types::{
            CopyTextButton, Document, FileMeta, InputMediaDocument, LoginUrl,
            SwitchInlineQueryChosenChat, WebAppInfo,
        };

        let url = reqwest::Url::parse("https://example.com").unwrap();
        let login_url = LoginUrl {
            url: reqwest::Url::parse("https://example.com/login").unwrap(),
            forward_text: None,
            bot_username: None,
            request_write_access: None,
        };
        let buttons = vec![
            RichMessageButton::url("Open", url.clone()).style(RichMessageButtonStyle::Primary),
            RichMessageButton::callback("Run", "act:1").style(RichMessageButtonStyle::Link),
            RichMessageButton::web_app("App", WebAppInfo { url: url.clone() })
                .style(RichMessageButtonStyle::Success),
            RichMessageButton::login("Login", login_url).style(RichMessageButtonStyle::Danger),
            RichMessageButton::switch_inline_query("Inline", "q"),
            RichMessageButton::switch_inline_query_current_chat("Here", "curr"),
            RichMessageButton::switch_inline_query_chosen_chat(
                "Pick",
                SwitchInlineQueryChosenChat {
                    query: Some("room".into()),
                    allow_user_chats: true,
                    allow_bot_chats: false,
                    allow_group_chats: true,
                    allow_channel_chats: false,
                },
            ),
            RichMessageButton::copy_text("Copy", CopyTextButton { text: "secret".into() }),
            RichMessageButton::disabled("Disabled"),
        ];
        for btn in &buttons {
            let v = serde_json::to_value(btn).unwrap();
            assert_eq!(serde_json::from_value::<RichMessageButton>(v).unwrap(), *btn);
        }

        // Unknown button style is omitted on serialize, unknown action fields
        // round-trip, and action-less buttons are rejected.
        let unknown_btn: RichMessageButton = serde_json::from_value(json!({
            "text": "Future",
            "style": "holographic",
            "future_action": {"x": 1}
        }))
        .unwrap();
        assert_eq!(unknown_btn.style, Some(RichMessageButtonStyle::Unknown));
        assert!(matches!(
            &unknown_btn.kind,
            RichMessageButtonKind::Unknown(m) if m.get("future_action") == Some(&json!({"x": 1}))
        ));
        let unknown_ser = serde_json::to_value(&unknown_btn).unwrap();
        assert_eq!(unknown_ser, json!({"text": "Future", "future_action": {"x": 1}}));
        let unknown_roundtrip: RichMessageButton = serde_json::from_value(unknown_ser).unwrap();
        assert_eq!(unknown_roundtrip.kind, unknown_btn.kind);

        assert!(serde_json::from_value::<RichMessageButton>(json!({"text": "NoAction"})).is_err());

        let rich_json = json!({
            "blocks": [
                {
                    "type": "paragraph",
                    "text": {"type": "button", "button": {"text": "Inline", "callback_data": "cb", "style": "link"}}
                },
                {
                    "type": "buttons",
                    "buttons": [
                        {"text": "Docs", "url": "https://example.com/docs", "style": "primary"},
                        {"text": "Wait", "disabled": {}}
                    ],
                    "align": "center"
                },
                {
                    "type": "expandable_blockquote",
                    "blocks": [{"type": "paragraph", "text": "Collapsed detail"}],
                    "credit": "Spec"
                },
                {
                    "type": "document",
                    "document": {
                        "file_id": "doc-1",
                        "file_unique_id": "doc-u1",
                        "file_name": "manual.pdf",
                        "mime_type": "application/pdf"
                    },
                    "caption": {"text": "Read me"}
                },
                {
                    "type": "table",
                    "cells": [[{"text": "C"}]],
                    "is_compact": true
                }
            ]
        });
        let parsed_rm: RichMessage = serde_json::from_value(rich_json.clone()).unwrap();
        let typed = parsed_rm.blocks_typed().unwrap();
        assert_eq!(typed.len(), 5);
        assert!(
            matches!(&typed[1], RichBlock::Buttons(b) if b.align == Some(RichBlockButtonsAlign::Center))
        );
        assert!(matches!(&typed[2], RichBlock::ExpandableBlockQuotation(q) if q.blocks.len() == 1));
        assert!(
            matches!(&typed[3], RichBlock::Document(RichBlockDocument { document: Document { file: FileMeta { id, .. }, .. }, .. }) if id.0 == "doc-1")
        );
        assert!(matches!(&typed[4], RichBlock::Table(t) if t.is_compact));

        let projected = parsed_rm.project();
        assert!(projected.text.contains("Docs"));
        assert!(projected.text.contains("Collapsed detail"));
        assert_eq!(projected.media.len(), 1);
        assert_eq!(projected.media[0].kind, RichMediaKind::Document);

        let input_blocks_json = json!([
            {
                "type": "buttons",
                "buttons": [{"text": "Go", "callback_data": "go", "style": "link"}],
                "align": "right"
            },
            {
                "type": "expandable_blockquote",
                "blocks": [{"type": "paragraph", "text": "Nested"}]
            },
            {
                "type": "document",
                "document": {"type": "document", "media": "doc-file-id"},
                "caption": {"text": "Manual"}
            },
            {
                "type": "table",
                "cells": [[{"text": "A", "align": "left", "valign": "middle"}]],
                "is_compact": true
            }
        ]);
        let input_blocks: Vec<InputRichBlock> =
            serde_json::from_value(input_blocks_json.clone()).unwrap();
        assert_eq!(serde_json::to_value(&input_blocks).unwrap(), input_blocks_json);

        // Missing or mismatched inner `type` tag in InputRichBlockDocument must fail.
        assert!(serde_json::from_value::<InputRichBlock>(json!({
            "type": "document",
            "document": {"media": "doc-1"}
        }))
        .is_err());
        assert!(serde_json::from_value::<InputRichBlock>(json!({
            "type": "document",
            "document": {"type": "photo", "media": "doc-1"}
        }))
        .is_err());
        let _ = InputRichBlockDocument {
            document: InputMediaDocument::new(crate::types::InputFile::file_id("doc-1".into())),
            caption: None,
        };
    }

    #[test]
    fn rich_quote_projection_joins_blocks_and_preserves_inline_sequences() {
        let multi_block = [json!("First paragraph"), json!("Second paragraph")];
        assert_eq!(
            RichMessage::project_rich_texts(&multi_block).text,
            "First paragraph\nSecond paragraph"
        );

        let with_trailing_newline = [json!("A\n"), json!("B")];
        assert_eq!(RichMessage::project_rich_texts(&with_trailing_newline).text, "A\n\nB");

        let inline_and_next =
            [json!(["Pay ", {"type": "bold", "text": "now"}]), json!("Next line")];
        assert_eq!(RichMessage::project_rich_texts(&inline_and_next).text, "Pay now\nNext line");

        let inline_only = [json!("Pay "), json!({"type": "bold", "text": "now"})];
        assert_eq!(RichMessage::project_inline(&inline_only).text, "Pay now");

        // Bot API 10.5 emits both legacy `text` and `blocks` for single-paragraph
        // `expandable_blockquote`; projection must not duplicate the quote.
        let expandable_10_5: RichMessage = serde_json::from_value(json!({"blocks": [{
            "type": "expandable_blockquote",
            "text": "Quote",
            "blocks": [{"type": "paragraph", "text": "Quote"}]
        }]}))
        .unwrap();
        assert_eq!(expandable_10_5.project().text, "Quote");

        // Legacy 10.3/10.4 `expandable_blockquote` with only `text` still projects.
        let expandable_legacy: RichMessage = serde_json::from_value(json!({"blocks": [{
            "type": "expandable_blockquote",
            "text": "Legacy quote"
        }]}))
        .unwrap();
        assert_eq!(expandable_legacy.project().text, "Legacy quote");
    }

    #[test]
    fn table_projection_skips_invisible_spanned_cells() {
        let rich: RichMessage = serde_json::from_value(json!({"blocks": [{
            "type": "table",
            "cells": [
                [{"text": "Merged", "colspan": 2}, {}],
                [{"text": "Tall", "rowspan": 3}, {"text": "R1C2"}],
                [{}, {"text": "R2C2"}],
                [{}, {}],
                [{"text": "A"}, {"text": ""}, {"text": "C"}],
                [{"text": "Left"}, {"text": "Right"}]
            ]
        }]}))
        .unwrap();
        assert_eq!(rich.project().text, "Merged\nTall | R1C2\nR2C2\nA |  | C\nLeft | Right");
    }

    #[test]
    fn unknown_list_type_and_table_cell_alignment_serialize_safely() {
        let body_cell: RichBlockTableCell = serde_json::from_value(json!({
            "text": "Cell",
            "align": "justify",
            "valign": "baseline"
        }))
        .unwrap();
        assert_eq!(body_cell.align, RichBlockTableCellAlign::Unknown);
        assert_eq!(body_cell.valign, RichBlockTableCellValign::Unknown);
        assert_eq!(
            serde_json::to_value(&body_cell).unwrap(),
            json!({"text": "Cell", "align": "left", "valign": "middle"})
        );

        let header_cell: RichBlockTableCell = serde_json::from_value(json!({
            "text": "Header",
            "is_header": true,
            "align": "justify",
            "valign": "baseline"
        }))
        .unwrap();
        assert_eq!(header_cell.align, RichBlockTableCellAlign::Unknown);
        assert_eq!(header_cell.valign, RichBlockTableCellValign::Unknown);
        assert_eq!(
            serde_json::to_value(&header_cell).unwrap(),
            json!({"text": "Header", "is_header": true, "align": "center", "valign": "middle"})
        );

        let list_item: RichBlockListItem = serde_json::from_value(json!({
            "label": "1.",
            "blocks": [{"type": "paragraph", "text": "Item"}],
            "type": "future_marker"
        }))
        .unwrap();
        assert_eq!(list_item.list_type, Some(RichBlockListItemType::Unknown));
        let list_item_json = serde_json::to_value(&list_item).unwrap();
        assert!(list_item_json.get("type").is_none());

        let input_list_item: InputRichBlockListItem = serde_json::from_value(json!({
            "blocks": [{"type": "paragraph", "text": "Item"}],
            "value": 42,
            "type": "future_marker"
        }))
        .unwrap();
        assert_eq!(input_list_item.value, Some(42));
        assert_eq!(input_list_item.list_type, Some(RichBlockListItemType::Unknown));
        let input_list_item_json = serde_json::to_value(&input_list_item).unwrap();
        assert!(input_list_item_json.get("type").is_none());
        assert_eq!(input_list_item_json["value"], 42);
    }
}
