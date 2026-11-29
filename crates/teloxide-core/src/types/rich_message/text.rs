use chrono::{DateTime, Utc};
use derive_more::derive::From;
use reqwest::Url;
use serde::{Deserialize, Serialize};

use crate::types::{CustomEmojiId, RichMessageButton, User};

/// This object represents a rich formatted text.
///
/// Currently, it can be either a plain string, a sequence of [`RichText`]
/// nodes, or a typed [`RichTextFormatted`] node.
///
/// [The official docs](https://core.telegram.org/bots/api#richtext).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize, From)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum RichText {
    /// Plain unformatted text.
    Plain(String),
    /// A sequence of rich text fragments.
    Sequence(Vec<RichText>),
    /// A typed rich text formatting node.
    #[from]
    Formatted(Box<RichTextFormatted>),
}

impl From<&str> for RichText {
    fn from(value: &str) -> Self {
        Self::Plain(value.to_owned())
    }
}

impl From<RichTextFormatted> for RichText {
    fn from(value: RichTextFormatted) -> Self {
        Self::Formatted(Box::new(value))
    }
}

/// Typed rich text formatting objects inside [`RichText`].
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RichTextFormatted {
    Bold(RichTextBold),
    Italic(RichTextItalic),
    Underline(RichTextUnderline),
    Strikethrough(RichTextStrikethrough),
    Spoiler(RichTextSpoiler),
    DateTime(RichTextDateTime),
    TextMention(RichTextTextMention),
    Subscript(RichTextSubscript),
    Superscript(RichTextSuperscript),
    Marked(RichTextMarked),
    Code(RichTextCode),
    CustomEmoji(RichTextCustomEmoji),
    MathematicalExpression(RichTextMathematicalExpression),
    Url(RichTextUrl),
    EmailAddress(RichTextEmailAddress),
    PhoneNumber(RichTextPhoneNumber),
    BankCardNumber(RichTextBankCardNumber),
    TonAddress(RichTextTonAddress),
    Mention(RichTextMention),
    Hashtag(RichTextHashtag),
    Cashtag(RichTextCashtag),
    BotCommand(RichTextBotCommand),
    Button(RichTextButton),
    Anchor(RichTextAnchor),
    AnchorLink(RichTextAnchorLink),
    Reference(RichTextReference),
    ReferenceLink(RichTextReferenceLink),
}

/// An inline button inside [`RichText`].
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbutton).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextButton {
    /// The button.
    pub button: RichMessageButton,
}

/// A bold text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbold).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBold {
    /// The text.
    pub text: RichText,
}

/// An italicized text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextitalic).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextItalic {
    /// The text.
    pub text: RichText,
}

/// An underlined text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextunderline).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextUnderline {
    /// The text.
    pub text: RichText,
}

/// A strikethrough text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextstrikethrough).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextStrikethrough {
    /// The text.
    pub text: RichText,
}

/// A text covered by a spoiler.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextspoiler).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSpoiler {
    /// The text.
    pub text: RichText,
}

/// Formatted date and time.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextdatetime).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextDateTime {
    /// The text.
    pub text: RichText,
    /// The Unix time associated with the entity.
    #[serde(with = "crate::types::serde_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "i64"))]
    pub unix_time: DateTime<Utc>,
    /// The string that defines the formatting of the date and time.
    pub date_time_format: String,
}

/// A mention of a Telegram user by their identifier.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexttextmention).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextTextMention {
    /// The text.
    pub text: RichText,
    /// The mentioned user.
    pub user: User,
}

/// A subscript text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextsubscript).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSubscript {
    /// The text.
    pub text: RichText,
}

/// A superscript text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextsuperscript).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSuperscript {
    /// The text.
    pub text: RichText,
}

/// A marked text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmarked).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMarked {
    /// The text.
    pub text: RichText,
}

/// A monowidth text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcode).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCode {
    /// The text.
    pub text: RichText,
}

/// A custom emoji.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcustomemoji).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCustomEmoji {
    /// Unique identifier of the custom emoji.
    pub custom_emoji_id: CustomEmojiId,
    /// Alternative emoji for the custom emoji.
    pub alternative_text: String,
}

/// A mathematical expression.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmathematicalexpression).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMathematicalExpression {
    /// The expression in LaTeX format.
    pub expression: String,
}

/// A text with a link.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexturl).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextUrl {
    /// The text.
    pub text: RichText,
    /// URL of the link.
    pub url: Url,
}

/// A text with an email address.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextemailaddress).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextEmailAddress {
    /// The text.
    pub text: RichText,
    /// The email address.
    pub email_address: String,
}

/// A text with a phone number.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextphonenumber).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextPhoneNumber {
    /// The text.
    pub text: RichText,
    /// The phone number.
    pub phone_number: String,
}

/// A text with a bank card number.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbankcardnumber).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBankCardNumber {
    /// The text.
    pub text: RichText,
    /// The bank card number.
    pub bank_card_number: String,
}

/// An address in the TON blockchain.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexttonaddress).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextTonAddress {
    /// Text of the address.
    pub text: RichText,
    /// The address.
    pub address: String,
}

/// A mention by a username.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmention).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMention {
    /// The text.
    pub text: RichText,
    /// The username.
    pub username: String,
}

/// A hashtag.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexthashtag).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextHashtag {
    /// The text.
    pub text: RichText,
    /// The hashtag.
    pub hashtag: String,
}

/// A cashtag.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcashtag).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCashtag {
    /// The text.
    pub text: RichText,
    /// The cashtag.
    pub cashtag: String,
}

/// A bot command.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbotcommand).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBotCommand {
    /// The text.
    pub text: RichText,
    /// The bot command.
    pub bot_command: String,
}

/// An anchor.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextanchor).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextAnchor {
    /// The name of the anchor.
    pub name: String,
}

/// A link to an anchor.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextanchorlink).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextAnchorLink {
    /// The link text.
    pub text: RichText,
    /// The name of the anchor. If empty, brings the user back to the top of the
    /// message.
    pub anchor_name: String,
}

/// A reference.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextreference).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextReference {
    /// Text of the reference.
    pub text: RichText,
    /// The name of the reference.
    pub name: String,
}

/// A link to a reference.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextreferencelink).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextReferenceLink {
    /// The link text.
    pub text: RichText,
    /// The name of the reference.
    pub reference_name: String,
}
