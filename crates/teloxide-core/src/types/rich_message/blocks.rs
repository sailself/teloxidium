use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::types::{
    Animation, Audio, Document, Location, PhotoSize, RichMessageButton, RichText, Video, Voice,
};

/// Caption of a rich formatted block.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockcaption).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockCaption {
    /// Block caption.
    pub text: RichText,
    /// Block credit corresponding to the HTML tag `<cite>`.
    pub credit: Option<RichText>,
}

/// Horizontal alignment of a table cell in a [`RichBlockTable`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichBlockTableCellAlign {
    Left,
    Center,
    Right,
    #[cfg_attr(test, schemars(skip))]
    #[serde(other)]
    Unknown,
}

/// Vertical alignment of a table cell in a [`RichBlockTable`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichBlockTableCellValign {
    Top,
    Middle,
    Bottom,
    #[cfg_attr(test, schemars(skip))]
    #[serde(other)]
    Unknown,
}

/// Cell in a table.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocktablecell).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockTableCell {
    /// Text in the cell. If omitted, then the cell is invisible.
    pub text: Option<RichText>,
    /// `true`, if the cell is a header cell.
    #[cfg_attr(test, schemars(default))]
    pub is_header: bool,
    /// Number of columns the cell spans if bigger than 1.
    pub colspan: Option<u32>,
    /// Number of rows the cell spans if bigger than 1.
    pub rowspan: Option<u32>,
    /// Horizontal cell content alignment.
    pub align: RichBlockTableCellAlign,
    /// Vertical cell content alignment.
    pub valign: RichBlockTableCellValign,
}

#[serde_with::skip_serializing_none]
#[derive(Serialize)]
struct RichBlockTableCellWire<'a> {
    text: Option<&'a RichText>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    is_header: bool,
    colspan: Option<u32>,
    rowspan: Option<u32>,
    align: RichBlockTableCellAlign,
    valign: RichBlockTableCellValign,
}

impl Serialize for RichBlockTableCell {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let align = match self.align {
            RichBlockTableCellAlign::Unknown if self.is_header => RichBlockTableCellAlign::Center,
            RichBlockTableCellAlign::Unknown => RichBlockTableCellAlign::Left,
            align => align,
        };
        let valign = match self.valign {
            RichBlockTableCellValign::Unknown => RichBlockTableCellValign::Middle,
            valign => valign,
        };
        RichBlockTableCellWire {
            text: self.text.as_ref(),
            is_header: self.is_header,
            colspan: self.colspan,
            rowspan: self.rowspan,
            align,
            valign,
        }
        .serialize(serializer)
    }
}

#[derive(Deserialize)]
struct RichBlockTableCellRaw {
    text: Option<RichText>,
    #[serde(default)]
    is_header: bool,
    colspan: Option<u32>,
    rowspan: Option<u32>,
    align: Option<RichBlockTableCellAlign>,
    valign: Option<RichBlockTableCellValign>,
}

impl<'de> Deserialize<'de> for RichBlockTableCell {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RichBlockTableCellRaw::deserialize(deserializer)?;
        Ok(Self {
            text: raw.text,
            is_header: raw.is_header,
            colspan: raw.colspan,
            rowspan: raw.rowspan,
            align: raw.align.unwrap_or(if raw.is_header {
                RichBlockTableCellAlign::Center
            } else {
                RichBlockTableCellAlign::Left
            }),
            valign: raw.valign.unwrap_or(RichBlockTableCellValign::Middle),
        })
    }
}

/// Ordering marker type for a [`RichBlockListItem`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum RichBlockListItemType {
    #[serde(rename = "a")]
    LowercaseLetters,
    #[serde(rename = "A")]
    UppercaseLetters,
    #[serde(rename = "i")]
    LowercaseRoman,
    #[serde(rename = "I")]
    UppercaseRoman,
    #[serde(rename = "1")]
    Decimal,
    #[cfg_attr(test, schemars(skip))]
    #[serde(other)]
    Unknown,
}

impl RichBlockListItemType {
    pub(crate) fn is_none_or_unknown(ty: &Option<Self>) -> bool {
        matches!(ty, None | Some(Self::Unknown))
    }
}

/// An item of a list.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocklistitem).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockListItem {
    /// Label of the item.
    pub label: String,
    /// The content of the item.
    pub blocks: Vec<RichBlock>,
    /// `true`, if the item has a checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,
    /// `true`, if the item has a checked checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,
    /// For ordered lists, the numeric value of the item label.
    pub value: Option<i64>,
    /// For ordered lists, the type of the item label.
    #[serde(rename = "type", skip_serializing_if = "RichBlockListItemType::is_none_or_unknown")]
    pub list_type: Option<RichBlockListItemType>,
}

/// This object represents a block in a rich formatted message.
///
/// [The official docs](https://core.telegram.org/bots/api#richblock).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
pub enum RichBlock {
    #[serde(rename = "paragraph")]
    Paragraph(RichBlockParagraph),
    #[serde(rename = "heading")]
    SectionHeading(RichBlockSectionHeading),
    #[serde(rename = "pre")]
    Preformatted(RichBlockPreformatted),
    #[serde(rename = "footer")]
    Footer(RichBlockFooter),
    #[serde(rename = "divider")]
    Divider(RichBlockDivider),
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression(RichBlockMathematicalExpression),
    #[serde(rename = "anchor")]
    Anchor(RichBlockAnchor),
    #[serde(rename = "list")]
    List(RichBlockList),
    #[serde(rename = "blockquote")]
    BlockQuotation(RichBlockBlockQuotation),
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(RichBlockExpandableBlockQuotation),
    #[serde(rename = "pullquote")]
    PullQuotation(RichBlockPullQuotation),
    #[serde(rename = "collage")]
    Collage(RichBlockCollage),
    #[serde(rename = "slideshow")]
    Slideshow(RichBlockSlideshow),
    #[serde(rename = "table")]
    Table(RichBlockTable),
    #[serde(rename = "details")]
    Details(RichBlockDetails),
    #[serde(rename = "map")]
    Map(RichBlockMap),
    #[serde(rename = "buttons")]
    Buttons(RichBlockButtons),
    #[serde(rename = "animation")]
    Animation(RichBlockAnimation),
    #[serde(rename = "audio")]
    Audio(RichBlockAudio),
    #[serde(rename = "document")]
    Document(RichBlockDocument),
    #[serde(rename = "photo")]
    Photo(RichBlockPhoto),
    #[serde(rename = "video")]
    Video(RichBlockVideo),
    #[serde(rename = "voice_note")]
    VoiceNote(RichBlockVoiceNote),
    #[serde(rename = "thinking")]
    Thinking(RichBlockThinking),
}

/// A text paragraph, corresponding to `<p>`.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockparagraph).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockParagraph {
    /// Text of the block.
    pub text: RichText,
}

/// A section heading (`<h1>`..`<h6>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblocksectionheading).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockSectionHeading {
    /// Text of the block.
    pub text: RichText,
    /// Relative size of the text font; 1-6 (1 is largest, 6 is smallest).
    pub size: u8,
}

/// A preformatted text block (`<pre><code>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockpreformatted).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPreformatted {
    /// Text of the block.
    pub text: RichText,
    /// The programming language of the text.
    pub language: Option<String>,
}

/// A footer (`<footer>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockfooter).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockFooter {
    /// Text of the block.
    pub text: RichText,
}

/// A divider (`<hr/>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdivider).
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDivider {}

/// A block with a mathematical expression in LaTeX format.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockmathematicalexpression).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockMathematicalExpression {
    /// The mathematical expression in LaTeX format.
    pub expression: String,
}

/// A block with an anchor (`<a name="...">`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockanchor).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAnchor {
    /// The name of the anchor.
    pub name: String,
}

/// A list of blocks (`<ul>` / `<ol>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblocklist).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockList {
    /// Items of the list.
    pub items: Vec<RichBlockListItem>,
}

/// A block quotation (`<blockquote>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<RichBlock>,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// A block quotation (`<blockquote>`), which can be expanded or collapsed back.
///
/// Matches Bot API 10.5's `blocks` representation directly.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockexpandableblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockExpandableBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<RichBlock>,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// Horizontal alignment of buttons inside [`RichBlockButtons`] or
/// [`InputRichBlockButtons`](crate::types::InputRichBlockButtons).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichBlockButtonsAlign {
    Left,
    Center,
    Right,
    #[cfg_attr(test, schemars(skip))]
    #[serde(other)]
    Unknown,
}

impl RichBlockButtonsAlign {
    pub(crate) fn is_none_or_unknown(align: &Option<Self>) -> bool {
        matches!(align, None | Some(Self::Unknown))
    }
}

/// A block containing a row of [`RichMessageButton`]s (`<tg-button-row>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockbuttons).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockButtons {
    /// The buttons.
    pub buttons: Vec<RichMessageButton>,
    /// Horizontal alignment of the buttons.
    #[serde(skip_serializing_if = "RichBlockButtonsAlign::is_none_or_unknown")]
    pub align: Option<RichBlockButtonsAlign>,
}

/// A quotation with centered text (`<aside>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockpullquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPullQuotation {
    /// Text of the block.
    pub text: RichText,
    /// Credit of the block.
    pub credit: Option<RichText>,
}

/// A collage (`<tg-collage>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockcollage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockCollage {
    /// Elements of the collage.
    pub blocks: Vec<RichBlock>,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A slideshow (`<tg-slideshow>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockslideshow).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockSlideshow {
    /// Elements of the slideshow.
    pub blocks: Vec<RichBlock>,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A table (`<table>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblocktable).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockTable {
    /// Cells of the table.
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// `true`, if the table has borders.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,
    /// `true`, if the table is striped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,
    /// `true`, if table cells have smaller indents.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,
    /// Caption of the table.
    pub caption: Option<RichText>,
}

/// An expandable block for details disclosure (`<details>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdetails).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDetails {
    /// Always shown summary of the block.
    pub summary: RichText,
    /// Content of the block.
    pub blocks: Vec<RichBlock>,
    /// `true`, if the content of the block is visible by default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}

/// A block with a map (`<tg-map>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockmap).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockMap {
    /// Location of the center of the map.
    pub location: Location,
    /// Map zoom level.
    pub zoom: u8,
    /// Expected width of the map.
    pub width: u32,
    /// Expected height of the map.
    pub height: u32,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with an animation.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockanimation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAnimation {
    /// The animation.
    pub animation: Animation,
    /// `true`, if the media preview is covered by a spoiler animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a music file.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockaudio).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAudio {
    /// The audio.
    pub audio: Audio,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a general document file (`<tg-document>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdocument).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDocument {
    /// The document.
    pub document: Document,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a photo.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockphoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPhoto {
    /// Available sizes of the photo.
    pub photo: Vec<PhotoSize>,
    /// `true`, if the media preview is covered by a spoiler animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a video.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockvideo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockVideo {
    /// The video.
    pub video: Video,
    /// `true`, if the media preview is covered by a spoiler animation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a voice note.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockvoicenote).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockVoiceNote {
    /// The voice note.
    pub voice_note: Voice,
    /// Caption of the block.
    pub caption: Option<RichBlockCaption>,
}

/// A block with a "Thinking..." placeholder (`<tg-thinking>`).
///
/// [The official docs](https://core.telegram.org/bots/api#richblockthinking).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockThinking {
    /// Text of the block.
    pub text: RichText,
}
