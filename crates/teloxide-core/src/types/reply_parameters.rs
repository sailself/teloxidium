use serde::{Deserialize, Serialize, Serializer};

use crate::types::{
    ChecklistTaskId, EphemeralMessageId, MessageEntity, MessageId, Recipient, RichText,
};

/// Describes reply parameters for the message that is being sent.
#[serde_with::skip_serializing_none]
#[derive(Default, Clone, Debug, Eq, Hash, PartialEq, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ReplyParameters {
    /// Identifier of the message that will be replied to in the current chat,
    /// or in the chat _chat\_id_ if it is specified. Required if
    /// `ephemeral_message_id` isn't specified.
    // Issue https://github.com/teloxide/teloxide/issues/1135
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,
    /// Identifier of the incoming ephemeral message that will be replied to in
    /// the current chat. A reply to an ephemeral message must itself be sent as
    /// an ephemeral message (for example, via
    /// [`SendMessage::ephemeral_message_parameters`](crate::payloads::SendMessage::ephemeral_message_parameters)
    /// on Bot API 10.3+ servers); otherwise Telegram ignores the ephemeral
    /// reply target and delivers a normal message. Ephemeral messages may only
    /// be replied to within 15 seconds of being sent. Required if `message_id`
    /// isn't specified.
    pub ephemeral_message_id: Option<EphemeralMessageId>,
    /// If the message to be replied to is from a different chat, unique
    /// identifier for the chat or username of the channel (in the format
    /// `@channelusername`). Not supported for messages sent on behalf of a
    /// business account.
    pub chat_id: Option<Recipient>,
    /// Pass _true_ if the message should be sent even if the specified message
    /// to be replied to is not found; can be used only for replies in the
    /// same chat and forum topic. Always `false` for replies in another chat or
    /// forum topic. Always `true` for messages sent on behalf of a business
    /// account.
    pub allow_sending_without_reply: Option<bool>,
    /// Quoted part of the message to be replied to; 0-1024 characters after
    /// entities parsing. The quote must be an exact substring of the message to
    /// be replied to, including _bold_, _italic_, _underline_, _strikethrough_,
    /// _spoiler_, _custom_emoji_, and _date_time_ entities. The message will
    /// fail to send if the quote isn't found in the original message.
    pub quote: Option<String>,
    /// Mode for parsing entities in the quote. See [formatting options] for
    /// more details.
    ///
    /// [formatting options]: https://core.telegram.org/bots/api#formatting-options
    pub quote_parse_mode: Option<String>,
    /// A JSON-serialized list of special entities that appear in the quote. It
    /// can be specified instead of quote_parse_mode.
    pub quote_entities: Option<Vec<MessageEntity>>,
    /// A JSON-serialized list of quoted parts of the rich message to be
    /// replied to. If non-empty, `quote`, `quote_parse_mode`, and
    /// `quote_entities` are ignored.
    pub quote_rich_texts: Option<Vec<RichText>>,
    /// Position of the quote in the original message in UTF-16 code units. For
    /// quotes from rich messages, it is the position in the text formed by
    /// joining plain texts of all quotable texts of the message, separated by
    /// line feeds.
    pub quote_position: Option<u32>,
    /// Identifier of the specific checklist task to be replied to
    pub checklist_task_id: Option<ChecklistTaskId>,
    /// Persistent identifier of the specific poll option to be replied to
    pub poll_option_id: Option<String>,
}

impl ReplyParameters {
    pub fn new(message_id: MessageId) -> Self {
        Self { message_id: Some(message_id), ..Self::default() }
    }

    /// Creates reply parameters targeting an incoming ephemeral message.
    ///
    /// Note that a reply to an ephemeral message must itself be sent as an
    /// ephemeral message (for example, with
    /// [`SendMessage::ephemeral_message_parameters`](crate::payloads::SendMessage::ephemeral_message_parameters)
    /// on Bot API 10.3+ servers) and sent within 15 seconds, otherwise Telegram
    /// drops the ephemeral reply target and sends a regular chat message.
    #[must_use]
    pub fn ephemeral(ephemeral_message_id: EphemeralMessageId) -> Self {
        Self { ephemeral_message_id: Some(ephemeral_message_id), ..Self::default() }
    }

    /// Setter for the `ephemeral_message_id` field.
    #[must_use]
    pub const fn ephemeral_message_id(mut self, ephemeral_message_id: EphemeralMessageId) -> Self {
        self.ephemeral_message_id = Some(ephemeral_message_id);
        self
    }

    /// Setter for the `chat_id` field
    pub fn chat_id(mut self, chat_id: Recipient) -> Self {
        self.chat_id = Some(chat_id);
        self
    }

    /// Sets the `allow_sending_without_reply_field` to _true_
    pub fn allow_sending_without_reply(mut self) -> Self {
        self.allow_sending_without_reply = Some(true);
        self
    }

    /// Setter for the `quote` field
    pub fn quote(mut self, quote: String) -> Self {
        self.quote = Some(quote);
        self
    }

    /// Setter for the `quote_rich_texts` field
    #[must_use]
    pub fn quote_rich_texts<C>(mut self, quote_rich_texts: C) -> Self
    where
        C: IntoIterator<Item = RichText>,
    {
        self.quote_rich_texts = Some(quote_rich_texts.into_iter().collect());
        self
    }

    /// Setter for the `checklist_task_id` field
    pub fn checklist_task_id(mut self, checklist_task_id: ChecklistTaskId) -> Self {
        self.checklist_task_id = Some(checklist_task_id);
        self
    }

    /// Setter for the `poll_option_id` field
    pub fn poll_option_id<T>(mut self, poll_option_id: T) -> Self
    where
        T: Into<String>,
    {
        self.poll_option_id = Some(poll_option_id.into());
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Serialize)]
struct ReplyParametersWire<'a> {
    #[serde(serialize_with = "crate::types::option_msg_id_as_int::serialize")]
    message_id: Option<MessageId>,
    ephemeral_message_id: Option<&'a EphemeralMessageId>,
    chat_id: Option<&'a Recipient>,
    allow_sending_without_reply: Option<bool>,
    quote: Option<&'a str>,
    quote_parse_mode: Option<&'a str>,
    quote_entities: Option<&'a [MessageEntity]>,
    quote_rich_texts: Option<&'a [RichText]>,
    quote_position: Option<u32>,
    checklist_task_id: Option<&'a ChecklistTaskId>,
    poll_option_id: Option<&'a str>,
}

impl Serialize for ReplyParameters {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Per Bot API 10.4, non-empty `quote_rich_texts` supersedes `quote`,
        // `quote_parse_mode`, and `quote_entities`; omit legacy quote fields on
        // the wire so Telegram's parser does not reject them first.
        let has_rich_quote = self.quote_rich_texts.as_ref().is_some_and(|v| !v.is_empty());
        let wire = ReplyParametersWire {
            message_id: self.message_id,
            ephemeral_message_id: self.ephemeral_message_id.as_ref(),
            chat_id: self.chat_id.as_ref(),
            allow_sending_without_reply: self.allow_sending_without_reply,
            quote: (!has_rich_quote).then_some(self.quote.as_deref()).flatten(),
            quote_parse_mode: (!has_rich_quote)
                .then_some(self.quote_parse_mode.as_deref())
                .flatten(),
            quote_entities: (!has_rich_quote).then_some(self.quote_entities.as_deref()).flatten(),
            quote_rich_texts: self.quote_rich_texts.as_deref(),
            quote_position: self.quote_position,
            checklist_task_id: self.checklist_task_id.as_ref(),
            poll_option_id: self.poll_option_id.as_deref(),
        };
        wire.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_option_id_roundtrip() {
        let minimal = ReplyParameters::new(MessageId(10));
        assert_eq!(serde_json::to_string(&minimal).unwrap(), r#"{"message_id":10}"#);

        let with_option = ReplyParameters::new(MessageId(10)).poll_option_id("opt-1");
        let json = serde_json::to_string(&with_option).unwrap();
        assert_eq!(json, r#"{"message_id":10,"poll_option_id":"opt-1"}"#);
        let parsed: ReplyParameters = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, with_option);

        let eph = ReplyParameters::ephemeral(EphemeralMessageId(77));
        let eph_json = serde_json::to_string(&eph).unwrap();
        assert_eq!(eph_json, r#"{"ephemeral_message_id":77}"#);
        let eph_parsed: ReplyParameters = serde_json::from_str(&eph_json).unwrap();
        assert_eq!(eph_parsed, eph);
        assert_eq!(eph_parsed.message_id, None);

        let with_rich =
            ReplyParameters::new(MessageId(10)).quote_rich_texts([RichText::Plain("hello".into())]);
        let rich_json = serde_json::to_string(&with_rich).unwrap();
        assert_eq!(rich_json, r#"{"message_id":10,"quote_rich_texts":["hello"]}"#);
        let rich_parsed: ReplyParameters = serde_json::from_str(&rich_json).unwrap();
        assert_eq!(rich_parsed, with_rich);

        let superseded = ReplyParameters {
            quote_parse_mode: Some("MarkdownV2".to_owned()),
            quote_entities: Some(vec![MessageEntity::bold(0, 4)]),
            ..ReplyParameters::new(MessageId(10)).quote("Acme Inc.".to_owned())
        }
        .quote_rich_texts([RichText::Plain("Rich quote".into())]);
        let superseded_val = serde_json::to_value(&superseded).unwrap();
        assert_eq!(
            superseded_val,
            serde_json::json!({
                "message_id": 10,
                "quote_rich_texts": ["Rich quote"]
            })
        );

        let empty_rich = ReplyParameters {
            message_id: Some(MessageId(10)),
            quote: Some("Acme Inc.".to_owned()),
            quote_parse_mode: Some("MarkdownV2".to_owned()),
            quote_rich_texts: Some(Vec::new()),
            ..ReplyParameters::default()
        };
        let empty_rich_val = serde_json::to_value(&empty_rich).unwrap();
        assert_eq!(
            empty_rich_val,
            serde_json::json!({
                "message_id": 10,
                "quote": "Acme Inc.",
                "quote_parse_mode": "MarkdownV2",
                "quote_rich_texts": []
            })
        );
    }
}
