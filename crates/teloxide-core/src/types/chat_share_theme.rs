use serde::{Deserialize, Serialize};

use crate::types::{CustomEmojiId, UniqueGift, UniqueGiftBackdropColors};

/// Describes an emoji used in a [`ChatShareTheme`].
///
/// [The official docs](https://core.telegram.org/bots/api#emojitype).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EmojiType {
    /// A regular emoji.
    Emoji(EmojiTypeEmoji),
    /// A custom emoji.
    CustomEmoji(EmojiTypeCustomEmoji),
}

/// A regular emoji.
///
/// [The official docs](https://core.telegram.org/bots/api#emojitypeemoji).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EmojiTypeEmoji {
    /// The emoji.
    pub emoji: String,
}

/// A custom emoji.
///
/// [The official docs](https://core.telegram.org/bots/api#emojitypecustomemoji).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct EmojiTypeCustomEmoji {
    /// Identifier of the custom emoji. Use
    /// [`GetCustomEmojiStickers`](crate::payloads::GetCustomEmojiStickers) to
    /// get full information about the sticker.
    pub custom_emoji_id: CustomEmojiId,
}

/// Describes the theme of the screen for sharing a link to a user or a chat.
///
/// [The official docs](https://core.telegram.org/bots/api#chatsharetheme).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatShareTheme {
    /// The theme with emoji placed on a background.
    Emoji(ChatShareThemeEmoji),
    /// The theme based on a unique gift owned by the user or the chat.
    UniqueGift(Box<ChatShareThemeUniqueGift>),
}

/// The share-link theme with emoji placed on a background.
///
/// [The official docs](https://core.telegram.org/bots/api#chatsharethemeemoji).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeEmoji {
    /// The emoji; 0-6 regular or custom emoji.
    pub emojis: Vec<EmojiType>,

    /// Identifier of the backdrop used as the background; `None` if the default
    /// background is used. Use
    /// [`GetChatShareThemeBackdrops`](crate::payloads::GetChatShareThemeBackdrops)
    /// to get details about the backdrop.
    pub background_backdrop_id: Option<i64>,
}

/// The share-link theme based on a unique gift owned by the user or the chat.
///
/// [The official docs](https://core.telegram.org/bots/api#chatsharethemeuniquegift).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeUniqueGift {
    /// The gift.
    pub gift: UniqueGift,
}

/// Describes a backdrop which can be used as the background of a theme for the
/// screen for sharing a link to a user or a chat.
///
/// [The official docs](https://core.telegram.org/bots/api#chatsharethemebackdrop).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop.
    pub id: i64,

    /// Name of the backdrop.
    pub name: String,

    /// Colors of the backdrop.
    pub colors: UniqueGiftBackdropColors,
}

/// Contains a list of backdrops which can be used as the background of a theme
/// for the screen for sharing a link to a user or a chat.
///
/// [The official docs](https://core.telegram.org/bots/api#chatsharethemebackdrops).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatShareThemeBackdrops {
    /// The list of backdrops.
    pub backdrops: Vec<ChatShareThemeBackdrop>,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, to_string};

    use super::*;

    #[test]
    fn share_theme_and_backdrops_roundtrip() {
        let emoji_theme_json = r#"{
            "type": "emoji",
            "emojis": [
                { "type": "emoji", "emoji": "🦀" },
                { "type": "custom_emoji", "custom_emoji_id": "ce-42" }
            ],
            "background_backdrop_id": 7
        }"#;
        let emoji_theme: ChatShareTheme = from_str(emoji_theme_json).unwrap();
        assert!(matches!(
            &emoji_theme,
            ChatShareTheme::Emoji(ChatShareThemeEmoji {
                emojis,
                background_backdrop_id: Some(7),
            }) if emojis.len() == 2
        ));
        assert_eq!(
            from_str::<ChatShareTheme>(&to_string(&emoji_theme).unwrap()).unwrap(),
            emoji_theme
        );

        let backdrops_json = r#"{
            "backdrops": [{
                "id": 7,
                "name": "Cobalt",
                "colors": {
                    "center_color": 1118481,
                    "edge_color": 2236962,
                    "symbol_color": 16777215,
                    "text_color": 16777215
                }
            }]
        }"#;
        let backdrops: ChatShareThemeBackdrops = from_str(backdrops_json).unwrap();
        assert_eq!(backdrops.backdrops.len(), 1);
        assert_eq!(backdrops.backdrops[0].name, "Cobalt");
        assert_eq!(
            from_str::<ChatShareThemeBackdrops>(&to_string(&backdrops).unwrap()).unwrap(),
            backdrops
        );
    }
}
