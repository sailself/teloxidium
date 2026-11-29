use serde::{Deserialize, Serialize};

use crate::types::{
    ButtonStyle, CopyTextButton, DisabledButton, LoginUrl, RichText, SwitchInlineQueryChosenChat,
    WebAppInfo,
};

/// Style of a [`RichMessageButton`].
///
/// [The official docs](https://core.telegram.org/bots/api#richmessagebutton).
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichMessageButtonStyle {
    /// Blue button style.
    Primary,
    /// Green button style.
    Success,
    /// Red button style.
    Danger,
    /// Shown as a regular link without borders; allowed only for callback
    /// buttons.
    Link,
    /// A style value unknown to this version of the library.
    #[serde(other)]
    #[cfg_attr(test, schemars(skip))]
    Unknown,
}

impl RichMessageButtonStyle {
    pub(crate) fn is_none_or_unknown(style: &Option<Self>) -> bool {
        matches!(style, None | Some(Self::Unknown))
    }
}

impl From<ButtonStyle> for RichMessageButtonStyle {
    fn from(value: ButtonStyle) -> Self {
        match value {
            ButtonStyle::Primary => Self::Primary,
            ButtonStyle::Success => Self::Success,
            ButtonStyle::Danger => Self::Danger,
            ButtonStyle::Unknown => Self::Unknown,
        }
    }
}

/// Represents a button in a [`RichMessage`](crate::types::RichMessage).
///
/// Exactly one of the fields other than `text` and `style` must be used to
/// specify the type of the button.
///
/// [The official docs](https://core.telegram.org/bots/api#richmessagebutton).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessageButton {
    /// Text of the button. May contain only plain text,
    /// [`RichTextCustomEmoji`](crate::types::RichTextCustomEmoji) and
    /// [`RichTextDateTime`](crate::types::RichTextDateTime) entities.
    pub text: RichText,

    /// Style of the button. If omitted, an app-specific style is used.
    #[serde(skip_serializing_if = "RichMessageButtonStyle::is_none_or_unknown")]
    pub style: Option<RichMessageButtonStyle>,

    /// Action carried by the button.
    #[serde(flatten)]
    pub kind: RichMessageButtonKind,
}

/// Action carried by a [`RichMessageButton`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(rename_all = "snake_case"))]
pub enum RichMessageButtonKind {
    /// HTTP or `tg://` URL to be opened when the button is pressed.
    Url(reqwest::Url),
    /// Data to be sent in a [`CallbackQuery`](crate::types::CallbackQuery) when
    /// the button is pressed, 1-64 bytes.
    CallbackData(String),
    /// Description of the Web App launched when the button is pressed.
    WebApp(WebAppInfo),
    /// HTTPS URL used to automatically authorize the user. Not supported for
    /// ephemeral messages.
    LoginUrl(LoginUrl),
    /// Prompts the user to select a chat and insert the bot's username and
    /// specified inline query.
    SwitchInlineQuery(String),
    /// Inserts the bot's username and specified inline query in the current
    /// chat.
    SwitchInlineQueryCurrentChat(String),
    /// Prompts the user to select a chat of the specified type and insert the
    /// inline query.
    SwitchInlineQueryChosenChat(SwitchInlineQueryChosenChat),
    /// Button that copies the specified text to the clipboard.
    CopyText(CopyTextButton),
    /// Disabled button that does nothing when pressed.
    Disabled(DisabledButton),
    /// A button kind unknown to this version of the library, preserving its
    /// raw JSON action fields across round-trips.
    #[cfg_attr(test, schemars(skip))]
    Unknown(serde_json::Map<String, serde_json::Value>),
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum KnownRichMessageButtonKindRef<'a> {
    Url(&'a reqwest::Url),
    CallbackData(&'a str),
    WebApp(&'a WebAppInfo),
    LoginUrl(&'a LoginUrl),
    SwitchInlineQuery(&'a str),
    SwitchInlineQueryCurrentChat(&'a str),
    SwitchInlineQueryChosenChat(&'a SwitchInlineQueryChosenChat),
    CopyText(&'a CopyTextButton),
    Disabled(&'a DisabledButton),
}

impl Serialize for RichMessageButtonKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let known = match self {
            Self::Url(v) => KnownRichMessageButtonKindRef::Url(v),
            Self::CallbackData(v) => KnownRichMessageButtonKindRef::CallbackData(v),
            Self::WebApp(v) => KnownRichMessageButtonKindRef::WebApp(v),
            Self::LoginUrl(v) => KnownRichMessageButtonKindRef::LoginUrl(v),
            Self::SwitchInlineQuery(v) => KnownRichMessageButtonKindRef::SwitchInlineQuery(v),
            Self::SwitchInlineQueryCurrentChat(v) => {
                KnownRichMessageButtonKindRef::SwitchInlineQueryCurrentChat(v)
            }
            Self::SwitchInlineQueryChosenChat(v) => {
                KnownRichMessageButtonKindRef::SwitchInlineQueryChosenChat(v)
            }
            Self::CopyText(v) => KnownRichMessageButtonKindRef::CopyText(v),
            Self::Disabled(v) => KnownRichMessageButtonKindRef::Disabled(v),
            Self::Unknown(extra) => return extra.serialize(serializer),
        };

        known.serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RichMessageButtonKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct RichMessageButtonKindVisitor;

        impl<'de> serde::de::Visitor<'de> for RichMessageButtonKindVisitor {
            type Value = RichMessageButtonKind;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a rich message button action")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut disabled: Option<DisabledButton> = None;
                let mut url: Option<reqwest::Url> = None;
                let mut login_url: Option<LoginUrl> = None;
                let mut callback_data: Option<String> = None;
                let mut web_app: Option<WebAppInfo> = None;
                let mut switch_inline_query: Option<String> = None;
                let mut switch_inline_query_current_chat: Option<String> = None;
                let mut switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat> = None;
                let mut copy_text: Option<CopyTextButton> = None;
                let mut extra = serde_json::Map::new();

                while let Some(key) = map.next_key::<std::borrow::Cow<'de, str>>()? {
                    match key.as_ref() {
                        "disabled" => disabled = map.next_value()?,
                        "url" => url = map.next_value()?,
                        "login_url" => login_url = map.next_value()?,
                        "callback_data" => callback_data = map.next_value()?,
                        "web_app" => web_app = map.next_value()?,
                        "switch_inline_query" => switch_inline_query = map.next_value()?,
                        "switch_inline_query_current_chat" => {
                            switch_inline_query_current_chat = map.next_value()?
                        }
                        "switch_inline_query_chosen_chat" => {
                            switch_inline_query_chosen_chat = map.next_value()?
                        }
                        "copy_text" => copy_text = map.next_value()?,
                        _ => {
                            extra.insert(key.into_owned(), map.next_value()?);
                        }
                    }
                }

                if let Some(v) = disabled {
                    Ok(RichMessageButtonKind::Disabled(v))
                } else if let Some(v) = url {
                    Ok(RichMessageButtonKind::Url(v))
                } else if let Some(v) = login_url {
                    Ok(RichMessageButtonKind::LoginUrl(v))
                } else if let Some(v) = callback_data {
                    Ok(RichMessageButtonKind::CallbackData(v))
                } else if let Some(v) = web_app {
                    Ok(RichMessageButtonKind::WebApp(v))
                } else if let Some(v) = switch_inline_query {
                    Ok(RichMessageButtonKind::SwitchInlineQuery(v))
                } else if let Some(v) = switch_inline_query_current_chat {
                    Ok(RichMessageButtonKind::SwitchInlineQueryCurrentChat(v))
                } else if let Some(v) = switch_inline_query_chosen_chat {
                    Ok(RichMessageButtonKind::SwitchInlineQueryChosenChat(v))
                } else if let Some(v) = copy_text {
                    Ok(RichMessageButtonKind::CopyText(v))
                } else if !extra.is_empty() {
                    Ok(RichMessageButtonKind::Unknown(extra))
                } else {
                    Err(serde::de::Error::custom(
                        "rich message button must specify an action field",
                    ))
                }
            }
        }

        deserializer.deserialize_map(RichMessageButtonKindVisitor)
    }
}

impl RichMessageButton {
    /// Creates a new [`RichMessageButton`].
    #[must_use]
    pub fn new<T>(text: T, kind: RichMessageButtonKind) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into(), style: None, kind }
    }

    /// Sets the `style` of this button.
    #[must_use]
    pub const fn style(mut self, val: RichMessageButtonStyle) -> Self {
        self.style = Some(val);
        self
    }

    /// Creates a [`RichMessageButton`] with [`RichMessageButtonKind::Url`].
    #[must_use]
    pub fn url<T>(text: T, url: reqwest::Url) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(text, RichMessageButtonKind::Url(url))
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::CallbackData`].
    #[must_use]
    pub fn callback<T, C>(text: T, callback_data: C) -> Self
    where
        T: Into<RichText>,
        C: Into<String>,
    {
        Self::new(text, RichMessageButtonKind::CallbackData(callback_data.into()))
    }

    /// Creates a [`RichMessageButton`] with [`RichMessageButtonKind::WebApp`].
    #[must_use]
    pub fn web_app<T>(text: T, web_app: WebAppInfo) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(text, RichMessageButtonKind::WebApp(web_app))
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::LoginUrl`].
    #[must_use]
    pub fn login<T>(text: T, url: LoginUrl) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(text, RichMessageButtonKind::LoginUrl(url))
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::SwitchInlineQuery`].
    #[must_use]
    pub fn switch_inline_query<T, S>(text: T, switch_inline_query: S) -> Self
    where
        T: Into<RichText>,
        S: Into<String>,
    {
        Self::new(text, RichMessageButtonKind::SwitchInlineQuery(switch_inline_query.into()))
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::SwitchInlineQueryCurrentChat`].
    #[must_use]
    pub fn switch_inline_query_current_chat<T, S>(
        text: T,
        switch_inline_query_current_chat: S,
    ) -> Self
    where
        T: Into<RichText>,
        S: Into<String>,
    {
        Self::new(
            text,
            RichMessageButtonKind::SwitchInlineQueryCurrentChat(
                switch_inline_query_current_chat.into(),
            ),
        )
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::SwitchInlineQueryChosenChat`].
    #[must_use]
    pub fn switch_inline_query_chosen_chat<T>(
        text: T,
        switch_inline_query_chosen_chat: SwitchInlineQueryChosenChat,
    ) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(
            text,
            RichMessageButtonKind::SwitchInlineQueryChosenChat(switch_inline_query_chosen_chat),
        )
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::CopyText`].
    #[must_use]
    pub fn copy_text<T>(text: T, copy_text: CopyTextButton) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(text, RichMessageButtonKind::CopyText(copy_text))
    }

    /// Creates a [`RichMessageButton`] with
    /// [`RichMessageButtonKind::Disabled`].
    #[must_use]
    pub fn disabled<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self::new(text, RichMessageButtonKind::Disabled(DisabledButton {}))
    }
}
