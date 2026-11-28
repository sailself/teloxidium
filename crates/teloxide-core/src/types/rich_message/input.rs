use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Describes a rich message to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessage).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessage {
    /// Content of the rich message to send described using HTML formatting.
    pub html: Option<String>,
    /// Content of the rich message to send described using Markdown formatting.
    pub markdown: Option<String>,
    /// Pass `true` if the rich message must be shown right-to-left.
    pub is_rtl: Option<bool>,
    /// Pass `true` to skip automatic detection of entities in the text.
    pub skip_entity_detection: Option<bool>,
}

#[serde_with::skip_serializing_none]
#[derive(Serialize, Deserialize)]
struct InputRichMessageRaw<'a> {
    html: Option<&'a str>,
    markdown: Option<&'a str>,
    is_rtl: Option<bool>,
    skip_entity_detection: Option<bool>,
}

#[serde_with::skip_serializing_none]
#[derive(Deserialize)]
struct InputRichMessageRawOwned {
    html: Option<String>,
    markdown: Option<String>,
    is_rtl: Option<bool>,
    skip_entity_detection: Option<bool>,
}

impl InputRichMessage {
    fn validate_source_fields(
        html: Option<&str>,
        markdown: Option<&str>,
    ) -> Result<(), &'static str> {
        match (html, markdown) {
            (Some(_), None) | (None, Some(_)) => Ok(()),
            _ => Err("InputRichMessage requires exactly one of `html` or `markdown`"),
        }
    }

    /// Creates an [`InputRichMessage`] with HTML formatting.
    pub fn html<S>(html: S) -> Self
    where
        S: Into<String>,
    {
        Self { html: Some(html.into()), markdown: None, is_rtl: None, skip_entity_detection: None }
    }

    /// Creates an [`InputRichMessage`] with Markdown formatting.
    pub fn markdown<S>(markdown: S) -> Self
    where
        S: Into<String>,
    {
        Self {
            html: None,
            markdown: Some(markdown.into()),
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Sets whether the rich message must be shown right-to-left.
    #[must_use]
    pub const fn is_rtl(mut self, val: bool) -> Self {
        self.is_rtl = Some(val);
        self
    }

    /// Sets whether automatic entity detection in the text should be skipped.
    #[must_use]
    pub const fn skip_entity_detection(mut self, val: bool) -> Self {
        self.skip_entity_detection = Some(val);
        self
    }
}

impl Serialize for InputRichMessage {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Self::validate_source_fields(self.html.as_deref(), self.markdown.as_deref())
            .map_err(serde::ser::Error::custom)?;
        InputRichMessageRaw {
            html: self.html.as_deref(),
            markdown: self.markdown.as_deref(),
            is_rtl: self.is_rtl,
            skip_entity_detection: self.skip_entity_detection,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for InputRichMessage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = InputRichMessageRawOwned::deserialize(deserializer)?;
        Self::validate_source_fields(raw.html.as_deref(), raw.markdown.as_deref())
            .map_err(serde::de::Error::custom)?;
        Ok(Self {
            html: raw.html,
            markdown: raw.markdown,
            is_rtl: raw.is_rtl,
            skip_entity_detection: raw.skip_entity_detection,
        })
    }
}

/// Represents the content of a rich message to be sent as the result of a
/// query.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessagecontent).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessageContent {
    /// The message to be sent. Only previously uploaded files may be used in
    /// the message.
    pub rich_message: InputRichMessage,
}

impl InputRichMessageContent {
    /// Creates an [`InputRichMessageContent`].
    #[must_use]
    pub const fn new(rich_message: InputRichMessage) -> Self {
        Self { rich_message }
    }
}
