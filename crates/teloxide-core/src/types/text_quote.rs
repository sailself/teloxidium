use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::{MessageEntity, RichMessage, RichMessageContent, RichText};

/// This object contains information about the quoted part of a message that is
/// replied to by the given message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TextQuote {
    /// Text of the quoted part of a message that is replied to by the given
    /// message; may be empty if the quote was chosen from a rich message
    pub text: String,
    /// Special entities that appear in the quote. Currently, only _bold_,
    /// _italic_, _underline_, _strikethrough_, _spoiler_, _custom_emoji_, and
    /// _date_time_ entities are kept in quotes.
    #[serde(default)]
    pub entities: Vec<MessageEntity>,
    /// Rich text of the quote if it was chosen from a rich message. The
    /// original JSON fragments are preserved in full.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(with = "Option<Vec<RichText>>"))]
    pub rich_texts: Option<Vec<Value>>,
    /// Approximate quote position in the original message in UTF-16 code units
    /// as specified by the sender. For quotes from rich messages, it is the
    /// position in the text formed by joining plain texts of all quotable texts
    /// of the message, separated by line feeds.
    pub position: u32,
    /// True, if the quote was chosen manually by the message sender. Otherwise,
    /// the quote was added automatically by the server.
    #[serde(default)]
    pub is_manual: bool,
}

impl TextQuote {
    /// Projects [`Self::rich_texts`] into plain text (with separate quoted
    /// texts joined by `\n`), entities, and mentions, if present.
    #[must_use]
    pub fn project_rich_texts(&self) -> Option<RichMessageContent> {
        self.rich_texts.as_deref().map(RichMessage::project_rich_texts)
    }

    /// Decodes [`Self::rich_texts`] into strongly-typed [`RichText`] values, if
    /// present.
    #[must_use]
    pub fn rich_texts_typed(&self) -> Option<Result<Vec<RichText>, serde_json::Error>> {
        self.rich_texts.as_ref().map(|items| items.iter().map(RichText::deserialize).collect())
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use serde_json::{from_str, to_string};

    use super::*;
    use crate::types::{
        CustomEmojiId, RichTextBold, RichTextCustomEmoji, RichTextDateTime, RichTextFormatted,
        RichTextItalic,
    };

    #[test]
    fn text_quote_rich_texts_typed_and_omitted() {
        let plain: TextQuote = from_str(r#"{"text":"hi","position":0}"#).unwrap();
        assert_eq!(plain.rich_texts, None);
        assert!(plain.rich_texts_typed().is_none());
        assert!(plain.project_rich_texts().is_none());

        let rich: TextQuote = from_str(
            r#"{
                "text": "",
                "position": 3,
                "rich_texts": [
                    [
                        "Pay ",
                        {"type":"bold","text":{"type":"italic","text":"now"}},
                        " ",
                        {"type":"custom_emoji","custom_emoji_id":"ce-7","alternative_text":"🚀"},
                        {"type":"date_time","text":"tomorrow","unix_time":1787600000,"date_time_format":"d"}
                    ],
                    "Next line"
                ]
            }"#,
        )
        .unwrap();
        let typed = rich.rich_texts_typed().unwrap().unwrap();
        assert_eq!(typed.len(), 2);
        let RichText::Sequence(first_block) = &typed[0] else {
            panic!("expected sequence in first quoted rich text");
        };
        assert_eq!(first_block.len(), 5);
        assert_eq!(
            first_block[1],
            RichText::Formatted(Box::new(RichTextFormatted::Bold(RichTextBold {
                text: RichText::Formatted(Box::new(RichTextFormatted::Italic(RichTextItalic {
                    text: RichText::Plain("now".into()),
                }))),
            })))
        );
        assert_eq!(
            first_block[3],
            RichText::Formatted(Box::new(RichTextFormatted::CustomEmoji(RichTextCustomEmoji {
                custom_emoji_id: CustomEmojiId("ce-7".into()),
                alternative_text: "🚀".into(),
            })))
        );
        assert_eq!(
            first_block[4],
            RichText::Formatted(Box::new(RichTextFormatted::DateTime(RichTextDateTime {
                text: RichText::Plain("tomorrow".into()),
                unix_time: DateTime::from_timestamp(1787600000, 0).unwrap(),
                date_time_format: "d".into(),
            })))
        );
        assert_eq!(typed[1], RichText::Plain("Next line".into()));
        let projected = rich.project_rich_texts().unwrap();
        assert_eq!(projected.text, "Pay now 🚀tomorrow\nNext line");
        assert_eq!(from_str::<TextQuote>(&to_string(&rich).unwrap()).unwrap(), rich);

        let multi_block: TextQuote = from_str(
            r#"{"text":"","position":0,"rich_texts":["First paragraph","Second paragraph"]}"#,
        )
        .unwrap();
        assert_eq!(
            multi_block.project_rich_texts().unwrap().text,
            "First paragraph\nSecond paragraph"
        );

        let inline_and_next: TextQuote = from_str(
            r#"{"text":"","position":0,"rich_texts":[["Pay ",{"type":"bold","text":"now"}],"Next line"]}"#,
        )
        .unwrap();
        assert_eq!(inline_and_next.project_rich_texts().unwrap().text, "Pay now\nNext line");
    }
}
