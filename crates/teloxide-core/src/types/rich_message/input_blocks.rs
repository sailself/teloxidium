use serde::{Deserialize, Serialize};

use crate::types::{
    input_file::InputFileLike, InputFile, InputMediaAnimation, InputMediaAudio, InputMediaDocument,
    InputMediaPhoto, InputMediaVideo, InputMediaVoiceNote, Location, RichBlockButtonsAlign,
    RichBlockCaption, RichBlockListItemType, RichBlockTableCell, RichMessageButton, RichText,
};

/// An item of a list to be sent in an [`InputRichBlockList`].
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocklistitem).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockListItem {
    /// The content of the item.
    pub blocks: Vec<InputRichBlock>,
    /// Pass `true` if the item has a checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,
    /// Pass `true` if the item has a checked checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,
    /// For ordered lists, the numeric value of the item label.
    pub value: Option<i32>,
    /// For ordered lists, the type of the item label.
    #[serde(rename = "type", skip_serializing_if = "RichBlockListItemType::is_none_or_unknown")]
    pub list_type: Option<RichBlockListItemType>,
}

/// Represents a block in a rich formatted message to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblock).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
pub enum InputRichBlock {
    #[serde(rename = "paragraph")]
    Paragraph(InputRichBlockParagraph),
    #[serde(rename = "heading")]
    SectionHeading(InputRichBlockSectionHeading),
    #[serde(rename = "pre")]
    Preformatted(InputRichBlockPreformatted),
    #[serde(rename = "footer")]
    Footer(InputRichBlockFooter),
    #[serde(rename = "divider")]
    Divider(InputRichBlockDivider),
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression(InputRichBlockMathematicalExpression),
    #[serde(rename = "anchor")]
    Anchor(InputRichBlockAnchor),
    #[serde(rename = "list")]
    List(InputRichBlockList),
    #[serde(rename = "blockquote")]
    BlockQuotation(InputRichBlockBlockQuotation),
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(InputRichBlockExpandableBlockQuotation),
    #[serde(rename = "pullquote")]
    PullQuotation(InputRichBlockPullQuotation),
    #[serde(rename = "collage")]
    Collage(InputRichBlockCollage),
    #[serde(rename = "slideshow")]
    Slideshow(InputRichBlockSlideshow),
    #[serde(rename = "table")]
    Table(InputRichBlockTable),
    #[serde(rename = "details")]
    Details(InputRichBlockDetails),
    #[serde(rename = "map")]
    Map(InputRichBlockMap),
    #[serde(rename = "buttons")]
    Buttons(InputRichBlockButtons),
    #[serde(rename = "animation")]
    Animation(InputRichBlockAnimation),
    #[serde(rename = "audio")]
    Audio(InputRichBlockAudio),
    #[serde(rename = "document")]
    Document(InputRichBlockDocument),
    #[serde(rename = "photo")]
    Photo(InputRichBlockPhoto),
    #[serde(rename = "video")]
    Video(InputRichBlockVideo),
    #[serde(rename = "voice_note")]
    VoiceNote(InputRichBlockVoiceNote),
    #[serde(rename = "thinking")]
    Thinking(InputRichBlockThinking),
}

impl InputRichBlock {
    pub(crate) fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::List(list) => {
                for item in &list.items {
                    for block in &item.blocks {
                        block.copy_files(into);
                    }
                }
            }
            Self::BlockQuotation(quote) => {
                for block in &quote.blocks {
                    block.copy_files(into);
                }
            }
            Self::ExpandableBlockQuotation(quote) => {
                for block in &quote.blocks {
                    block.copy_files(into);
                }
            }
            Self::Collage(collage) => {
                for block in &collage.blocks {
                    block.copy_files(into);
                }
            }
            Self::Slideshow(slideshow) => {
                for block in &slideshow.blocks {
                    block.copy_files(into);
                }
            }
            Self::Details(details) => {
                for block in &details.blocks {
                    block.copy_files(into);
                }
            }
            Self::Animation(b) => {
                b.animation.media.copy_into(into);
                if let Some(thumb) = &b.animation.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Audio(b) => {
                b.audio.media.copy_into(into);
                if let Some(thumb) = &b.audio.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Document(b) => {
                b.document.media.copy_into(into);
                if let Some(thumb) = &b.document.thumbnail {
                    thumb.copy_into(into);
                }
            }
            Self::Photo(b) => b.photo.media.copy_into(into),
            Self::Video(b) => {
                b.video.media.copy_into(into);
                if let Some(thumb) = &b.video.thumbnail {
                    thumb.copy_into(into);
                }
                if let Some(cover) = &b.video.cover {
                    cover.copy_into(into);
                }
            }
            Self::VoiceNote(b) => b.voice_note.media.copy_into(into),
            Self::Paragraph(_)
            | Self::SectionHeading(_)
            | Self::Preformatted(_)
            | Self::Footer(_)
            | Self::Divider(_)
            | Self::MathematicalExpression(_)
            | Self::Anchor(_)
            | Self::PullQuotation(_)
            | Self::Table(_)
            | Self::Map(_)
            | Self::Buttons(_)
            | Self::Thinking(_) => {}
        }
    }

    pub(crate) fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        match self {
            Self::List(list) => {
                for item in &mut list.items {
                    for block in &mut item.blocks {
                        block.move_files(into);
                    }
                }
            }
            Self::BlockQuotation(quote) => {
                for block in &mut quote.blocks {
                    block.move_files(into);
                }
            }
            Self::ExpandableBlockQuotation(quote) => {
                for block in &mut quote.blocks {
                    block.move_files(into);
                }
            }
            Self::Collage(collage) => {
                for block in &mut collage.blocks {
                    block.move_files(into);
                }
            }
            Self::Slideshow(slideshow) => {
                for block in &mut slideshow.blocks {
                    block.move_files(into);
                }
            }
            Self::Details(details) => {
                for block in &mut details.blocks {
                    block.move_files(into);
                }
            }
            Self::Animation(b) => {
                b.animation.media.move_into(into);
                if let Some(thumb) = &mut b.animation.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Audio(b) => {
                b.audio.media.move_into(into);
                if let Some(thumb) = &mut b.audio.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Document(b) => {
                b.document.media.move_into(into);
                if let Some(thumb) = &mut b.document.thumbnail {
                    thumb.move_into(into);
                }
            }
            Self::Photo(b) => b.photo.media.move_into(into),
            Self::Video(b) => {
                b.video.media.move_into(into);
                if let Some(thumb) = &mut b.video.thumbnail {
                    thumb.move_into(into);
                }
                if let Some(cover) = &mut b.video.cover {
                    cover.move_into(into);
                }
            }
            Self::VoiceNote(b) => b.voice_note.media.move_into(into),
            Self::Paragraph(_)
            | Self::SectionHeading(_)
            | Self::Preformatted(_)
            | Self::Footer(_)
            | Self::Divider(_)
            | Self::MathematicalExpression(_)
            | Self::Anchor(_)
            | Self::PullQuotation(_)
            | Self::Table(_)
            | Self::Map(_)
            | Self::Buttons(_)
            | Self::Thinking(_) => {}
        }
    }
}

/// A text paragraph to be sent (`<p>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockparagraph).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockParagraph {
    /// Text of the block.
    pub text: RichText,
}

/// A section heading to be sent (`<h1>`..`<h6>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocksectionheading).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockSectionHeading {
    /// Text of the block.
    pub text: RichText,
    /// Relative size of the text font; 1-6 (1 is largest, 6 is smallest).
    pub size: u8,
}

/// A preformatted text block to be sent (`<pre><code>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockpreformatted).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPreformatted {
    /// Text of the block.
    pub text: RichText,
    /// The programming language of the text.
    pub language: Option<String>,
}

/// A footer to be sent (`<footer>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockfooter).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockFooter {
    /// Text of the block.
    pub text: RichText,
}

/// A divider to be sent (`<hr/>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdivider).
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDivider {}

/// A mathematical expression block in LaTeX format to be sent
/// (`<tg-math-block>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMathematicalExpression {
    /// The mathematical expression in LaTeX format.
    pub expression: String,
}

/// An anchor block to be sent (`<a name="...">`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockanchor).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAnchor {
    /// The name of the anchor.
    pub name: String,
}

/// A list of blocks to be sent (`<ul>` / `<ol>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocklist).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockList {
    /// Items of the list.
    pub items: Vec<InputRichBlockListItem>,
}

/// A block quotation to be sent (`<blockquote>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// An expandable block quotation to be sent (`<blockquote expandable>`).
///
/// Matches Bot API 10.5's `blocks` representation directly.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// A block containing buttons to be sent (`<tg-button-row>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockbuttons).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockButtons {
    /// List of 1-8 buttons to send.
    pub buttons: Vec<RichMessageButton>,
    /// Horizontal alignment of the buttons.
    #[serde(skip_serializing_if = "RichBlockButtonsAlign::is_none_or_unknown")]
    pub align: Option<RichBlockButtonsAlign>,
}

/// A pull quotation with centered text to be sent (`<aside>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockpullquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPullQuotation {
    /// Text of the block.
    pub text: RichText,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// A collage to be sent (`<tg-collage>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockcollage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockCollage {
    /// Elements of the collage.
    pub blocks: Vec<InputRichBlock>,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A slideshow to be sent (`<tg-slideshow>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockslideshow).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockSlideshow {
    /// Elements of the slideshow.
    pub blocks: Vec<InputRichBlock>,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A table to be sent (`<table>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocktable).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockTable {
    /// Cells of the table.
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Pass `true` if the table has borders.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,
    /// Pass `true` if the table is striped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,
    /// Pass `true` if table cells must have smaller indents.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,
    /// Caption of the table.
    pub caption: Option<RichText>,
}

/// An expandable block for details disclosure to be sent (`<details>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdetails).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDetails {
    /// Always shown summary of the block.
    pub summary: RichText,
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Pass `true` if the content of the block is visible by default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}

/// A map block to be sent (`<tg-map>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockmap).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMap {
    /// Location of the center of the map.
    pub location: Location,
    /// Map zoom level; 0-24.
    pub zoom: Option<u8>,
    /// Map width; 0-10000.
    pub width: Option<u32>,
    /// Map height; 0-10000.
    pub height: Option<u32>,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

macro_rules! tagged_input_media_serde {
    ($mod_name:ident, $ty:ty, $tag:literal) => {
        mod $mod_name {
            use std::borrow::Cow;

            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            use super::*;

            #[derive(Serialize)]
            struct TaggedRef<'a> {
                #[serde(rename = "type")]
                kind: &'static str,
                #[serde(flatten)]
                inner: &'a $ty,
            }

            #[derive(Deserialize)]
            struct TaggedOwned<'a> {
                #[serde(rename = "type", borrow)]
                kind: Cow<'a, str>,
                #[serde(flatten)]
                inner: $ty,
            }

            pub(super) fn serialize<S>(value: &$ty, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                TaggedRef { kind: $tag, inner: value }.serialize(serializer)
            }

            pub(super) fn deserialize<'de, D>(deserializer: D) -> Result<$ty, D::Error>
            where
                D: Deserializer<'de>,
            {
                let tagged = TaggedOwned::deserialize(deserializer)?;
                if tagged.kind != $tag {
                    return Err(serde::de::Error::custom(format!(
                        "expected `type` tag {:?}, got {:?}",
                        $tag, tagged.kind
                    )));
                }
                Ok(tagged.inner)
            }
        }
    };
}

tagged_input_media_serde!(serde_tagged_animation, InputMediaAnimation, "animation");
tagged_input_media_serde!(serde_tagged_audio, InputMediaAudio, "audio");
tagged_input_media_serde!(serde_tagged_document, InputMediaDocument, "document");
tagged_input_media_serde!(serde_tagged_photo, InputMediaPhoto, "photo");
tagged_input_media_serde!(serde_tagged_video, InputMediaVideo, "video");
tagged_input_media_serde!(serde_tagged_voice_note, InputMediaVoiceNote, "voice_note");

/// An animation block to be sent (`<video>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockanimation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAnimation {
    /// The animation. Caption is ignored.
    #[serde(with = "serde_tagged_animation")]
    #[cfg_attr(test, schemars(with = "InputMediaAnimation"))]
    pub animation: InputMediaAnimation,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// An audio block to be sent (`<audio>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockaudio).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAudio {
    /// The audio. Caption is ignored.
    #[serde(with = "serde_tagged_audio")]
    #[cfg_attr(test, schemars(with = "InputMediaAudio"))]
    pub audio: InputMediaAudio,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a general file to be sent (`<tg-document>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdocument).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDocument {
    /// The document. Caption is ignored.
    #[serde(with = "serde_tagged_document")]
    #[cfg_attr(test, schemars(with = "InputMediaDocument"))]
    pub document: InputMediaDocument,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A photo block to be sent (`<img>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockphoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPhoto {
    /// The photo. Caption is ignored.
    #[serde(with = "serde_tagged_photo")]
    #[cfg_attr(test, schemars(with = "InputMediaPhoto"))]
    pub photo: InputMediaPhoto,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A video block to be sent (`<video>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockvideo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockVideo {
    /// The video. Caption is ignored.
    #[serde(with = "serde_tagged_video")]
    #[cfg_attr(test, schemars(with = "InputMediaVideo"))]
    pub video: InputMediaVideo,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A voice note block to be sent (`<audio>`).
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockvoicenote).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockVoiceNote {
    /// The voice note. Caption is ignored.
    #[serde(with = "serde_tagged_voice_note")]
    #[cfg_attr(test, schemars(with = "InputMediaVoiceNote"))]
    pub voice_note: InputMediaVoiceNote,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A "Thinking..." placeholder block to be sent (`<tg-thinking>`).
///
/// May be used only in `sendRichMessageDraft`.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockthinking).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockThinking {
    /// Text of the block.
    pub text: RichText,
}
