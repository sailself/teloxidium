use serde::{Deserialize, Deserializer, Serialize};

use crate::types::{
    input_file::InputFileLike, InputFile, InputMediaAnimation, InputMediaAudio, InputMediaDocument,
    InputMediaPhoto, InputMediaVideo, InputMediaVoiceNote, InputRichBlock,
};

/// Media element embedded in an outgoing [`InputRichMessage`].
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessagemedia).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a `tg://photo?id=`,
    /// `tg://video?id=`, `tg://audio?id=`, or (Bot API 10.3+)
    /// `tg://document?id=` link. 1-64 characters, only `A-Z`, `a-z`, `0-9`,
    /// `_` and `-` are allowed.
    pub id: String,

    /// The media to be sent. Everything except the media itself and its
    /// properties is ignored.
    pub media: InputRichMessageMediaKind,
}

impl InputRichMessageMedia {
    /// Creates an [`InputRichMessageMedia`].
    pub fn new<S, M>(id: S, media: M) -> Self
    where
        S: Into<String>,
        M: Into<InputRichMessageMediaKind>,
    {
        Self { id: id.into(), media: media.into() }
    }

    pub(crate) fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.media.copy_files(into);
    }

    pub(crate) fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.media.move_files(into);
    }
}

/// Inner media payload for [`InputRichMessageMedia`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, derive_more::From)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputRichMessageMediaKind {
    Animation(InputMediaAnimation),
    Audio(InputMediaAudio),
    /// General document attachment in rich messages (supported on Bot API 10.3+
    /// servers).
    Document(InputMediaDocument),
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
    VoiceNote(InputMediaVoiceNote),
}

impl InputRichMessageMediaKind {
    pub(crate) fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::Animation(m) => {
                m.media.copy_into(into);
                if let Some(thumb) = &m.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Audio(m) => {
                m.media.copy_into(into);
                if let Some(thumb) = &m.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Document(m) => {
                m.media.copy_into(into);
                if let Some(thumb) = &m.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Photo(m) => m.media.copy_into(into),
            Self::Video(m) => {
                m.media.copy_into(into);
                if let Some(thumb) = &m.thumbnail {
                    thumb.copy_into(into);
                }
                if let Some(cover) = &m.cover {
                    cover.copy_into(into);
                }
            }
            Self::VoiceNote(m) => m.media.copy_into(into),
        }
    }

    pub(crate) fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::Animation(m) => {
                m.media.move_into(into);
                if let Some(thumb) = &mut m.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Audio(m) => {
                m.media.move_into(into);
                if let Some(thumb) = &mut m.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Document(m) => {
                m.media.move_into(into);
                if let Some(thumb) = &mut m.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Photo(m) => m.media.move_into(into),
            Self::Video(m) => {
                m.media.move_into(into);
                if let Some(thumb) = &mut m.thumbnail {
                    thumb.move_into(into);
                }
                if let Some(cover) = &mut m.cover {
                    cover.move_into(into);
                }
            }
            Self::VoiceNote(m) => m.media.move_into(into),
        }
    }
}

/// Describes a rich message to be sent.
///
/// Exactly one of `html`, `markdown`, or `blocks` must be provided for a valid
/// request. Direct upload of new files and explicit upload of files by a URL
/// aren't supported for [`InputRichMessageContent`], inline
/// `editMessageText`, or `sendRichMessageDraft`.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessage {
    /// Content of the rich message to send described as a list of blocks.
    pub blocks: Option<Vec<InputRichBlock>>,
    /// Content of the rich message to send described using HTML formatting.
    pub html: Option<String>,
    /// Content of the rich message to send described using Markdown formatting.
    pub markdown: Option<String>,
    /// List of media referenced in the `markdown` or `html` fields via
    /// `tg://photo?id=`, `tg://video?id=`, `tg://audio?id=`, or (Bot API
    /// 10.3+) `tg://document?id=` links.
    pub media: Option<Vec<InputRichMessageMedia>>,
    /// Pass `true` if the rich message must be shown right-to-left.
    pub is_rtl: Option<bool>,
    /// Pass `true` to skip automatic detection of entities in the text.
    pub skip_entity_detection: Option<bool>,
}

#[serde_with::skip_serializing_none]
#[derive(Deserialize)]
struct InputRichMessageRawOwned {
    blocks: Option<Vec<InputRichBlock>>,
    html: Option<String>,
    markdown: Option<String>,
    media: Option<Vec<InputRichMessageMedia>>,
    is_rtl: Option<bool>,
    skip_entity_detection: Option<bool>,
}

impl InputRichMessage {
    fn validate_source_fields(
        blocks: Option<&[InputRichBlock]>,
        html: Option<&str>,
        markdown: Option<&str>,
    ) -> Result<(), &'static str> {
        let count = blocks.is_some() as u8 + html.is_some() as u8 + markdown.is_some() as u8;
        if count == 1 {
            Ok(())
        } else {
            Err("InputRichMessage requires exactly one of `html`, `markdown`, or `blocks`")
        }
    }

    /// Validates that exactly one of `blocks`, `html`, or `markdown` is set.
    pub fn validate(&self) -> Result<(), &'static str> {
        Self::validate_source_fields(
            self.blocks.as_deref(),
            self.html.as_deref(),
            self.markdown.as_deref(),
        )
    }

    /// Creates an [`InputRichMessage`] described as a list of blocks.
    pub fn blocks<I>(blocks: I) -> Self
    where
        I: IntoIterator<Item = InputRichBlock>,
    {
        Self {
            blocks: Some(blocks.into_iter().collect()),
            html: None,
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Creates an [`InputRichMessage`] with HTML formatting.
    pub fn html<S>(html: S) -> Self
    where
        S: Into<String>,
    {
        Self {
            blocks: None,
            html: Some(html.into()),
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Creates an [`InputRichMessage`] with Markdown formatting.
    pub fn markdown<S>(markdown: S) -> Self
    where
        S: Into<String>,
    {
        Self {
            blocks: None,
            html: None,
            markdown: Some(markdown.into()),
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Sets media elements referenced by HTML or Markdown formatting.
    #[must_use]
    pub fn media<I>(mut self, media: I) -> Self
    where
        I: IntoIterator<Item = InputRichMessageMedia>,
    {
        self.media = Some(media.into_iter().collect());
        self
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

    pub(crate) fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        if let Some(media) = &self.media {
            for item in media {
                item.copy_files(into);
            }
        }
        if let Some(blocks) = &self.blocks {
            for block in blocks {
                block.copy_files(into);
            }
        }
    }

    pub(crate) fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        if let Some(media) = &mut self.media {
            for item in media {
                item.move_files(into);
            }
        }
        if let Some(blocks) = &mut self.blocks {
            for block in blocks {
                block.move_files(into);
            }
        }
    }
}

impl<'de> Deserialize<'de> for InputRichMessage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = InputRichMessageRawOwned::deserialize(deserializer)?;
        Self::validate_source_fields(
            raw.blocks.as_deref(),
            raw.html.as_deref(),
            raw.markdown.as_deref(),
        )
        .map_err(serde::de::Error::custom)?;
        Ok(Self {
            blocks: raw.blocks,
            html: raw.html,
            markdown: raw.markdown,
            media: raw.media,
            is_rtl: raw.is_rtl,
            skip_entity_detection: raw.skip_entity_detection,
        })
    }
}

/// Represents the content of a rich message to be sent as the result of a
/// query.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessagecontent).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
