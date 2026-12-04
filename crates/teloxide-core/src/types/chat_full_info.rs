use chrono::{DateTime, Utc};
use derive_more::derive::From;
use serde::{Deserialize, Serialize};

use crate::types::{
    AcceptedGiftTypes, Audio, Birthdate, BusinessIntro, BusinessLocation, BusinessOpeningHours,
    Chat, ChatId, ChatLocation, ChatPermissions, ChatPhoto, ChatShareTheme, Message, ReactionType,
    Seconds, TonWalletCard, UniqueGiftColors, User, UserRating,
};

/// Custom emoji identifier.
#[derive(
    Default,
    Clone,
    Debug,
    derive_more::Display,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From
)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
#[from(&'static str, String)]
pub struct CustomEmojiId(pub String);

/// This object contains full information about a chat.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatFullInfo {
    /// A unique identifier for this chat.
    pub id: ChatId,

    #[serde(flatten)]
    pub kind: ChatFullInfoKind,

    /// A chat photo.
    pub photo: Option<ChatPhoto>,

    /// The most recent pinned message (by sending date).
    pub pinned_message: Option<Box<Message>>,

    /// The time after which all messages sent to the chat will be automatically
    /// deleted; in seconds.
    pub message_auto_delete_time: Option<Seconds>,

    /// `true`, if non-administrators can only get the list of bots and
    /// administrators in the chat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_hidden_members: bool,

    /// `true`, if aggressive anti-spam checks are enabled in the supergroup.
    /// The field is only available to chat administrators.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_aggressive_anti_spam_enabled: bool,

    /// Information about types of gifts that are accepted by the chat or by the
    /// corresponding user for private chats
    pub accepted_gift_types: AcceptedGiftTypes,

    /// Identifier of the accent color for the chat name and backgrounds of the
    /// chat photo, reply header, and link preview. See [accent colors] for more
    /// details.
    ///
    /// [accent colors]: https://core.telegram.org/bots/api#accent-colors
    #[serde(default)]
    pub accent_color_id: u8,

    /// Custom emoji identifier of the emoji chosen by the chat for the reply
    /// header and link preview background
    pub background_custom_emoji_id: Option<CustomEmojiId>,

    /// Identifier of the accent color for the chat's profile background. See
    /// [profile accent colors] for more details.
    ///
    /// [profile accent colors]: https://core.telegram.org/bots/api#profile-accent-colors
    pub profile_accent_color_id: Option<u8>,

    /// Custom emoji identifier of the emoji chosen by the chat for its profile
    /// background
    pub profile_background_custom_emoji_id: Option<CustomEmojiId>,

    /// Custom emoji identifier of emoji status of the other party in a private
    /// chat.
    pub emoji_status_custom_emoji_id: Option<CustomEmojiId>,

    /// Expiration date of the emoji status of the chat or the other party in a
    /// private chat, in Unix time, if any
    #[serde(default, with = "crate::types::serde_opt_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "Option<i64>"))]
    pub emoji_status_expiration_date: Option<DateTime<Utc>>,

    /// True, if new chat members will have access to old messages; available
    /// only to chat administrators.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_visible_history: bool,

    /// The maximum number of reactions that can be set on a message in the
    /// chat
    pub max_reaction_count: u8,

    /// The color scheme based on a unique gift that must be used for the
    /// chat's name, message replies and link previews
    pub unique_gift_colors: Option<UniqueGiftColors>,

    /// The number of Telegram Stars a general user has to pay to send a
    /// message to the chat
    pub paid_message_star_count: Option<u32>,

    /// The bot that processes join request queries in the chat. The field is
    /// only available to chat administrators.
    pub guard_bot: Option<User>,

    /// The community to which the chat belongs.
    pub community: Option<crate::types::Community>,

    /// For private chats, supergroups and channels, the theme of the screen
    /// for sharing a link to the user or the chat; `None` if the default
    /// theme is used.
    pub share_theme: Option<ChatShareTheme>,
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum ChatFullInfoKind {
    Public(Box<ChatFullInfoPublic>),
    Private(Box<ChatFullInfoPrivate>),
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatFullInfoPublic {
    /// A title, for supergroups, channels and group chats.
    pub title: Option<String>,

    #[serde(flatten)]
    pub kind: ChatFullInfoPublicKind,

    /// A description, for groups, supergroups and channel chats.
    pub description: Option<String>,

    /// A chat invite link, for groups, supergroups and channel chats. Each
    /// administrator in a chat generates their own invite links, so the
    /// bot must first generate the link using
    /// [`ExportChatInviteLink`].
    ///
    /// [`ExportChatInviteLink`]:
    /// crate::payloads::ExportChatInviteLink
    pub invite_link: Option<String>,

    /// `true`, if messages from the chat can't be forwarded to other chats.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_protected_content: bool,

    /// List of available reactions allowed in the chat. If omitted, then all
    /// emoji reactions are allowed.
    pub available_reactions: Option<Vec<ReactionType>>,
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(from = "serde_helper::ChatPrivateFullInfo", into = "serde_helper::ChatPrivateFullInfo")]
pub struct ChatFullInfoPrivate {
    /// A username, for private chats, supergroups and channels if
    /// available.
    pub username: Option<String>,

    /// A first name of the other party in a private chat.
    pub first_name: Option<String>,

    /// A last name of the other party in a private chat.
    pub last_name: Option<String>,

    /// Bio of the other party in a private chat.
    pub bio: Option<String>,

    /// `true`, if privacy settings of the other party in the private chat
    /// allows to use `tg://user?id=<user_id>` links only in chats with the
    /// user.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_private_forwards: bool,

    /// `true`, if the privacy settings of the other party restrict sending
    /// voice and video note messages in the private chat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_restricted_voice_and_video_messages: bool,

    /// For private chats, the personal channel of the user.
    pub personal_chat: Option<Box<Chat>>,

    /// For private chats, the date of birth of the user.
    pub birthdate: Option<Birthdate>,

    /// For private chats, the rating of the user if any.
    pub rating: Option<UserRating>,

    /// For private chats, the first audio added to the profile of the user.
    pub first_profile_audio: Option<Audio>,

    /// For private chats with business accounts, the intro of the business.
    pub business_intro: Option<BusinessIntro>,

    /// For private chats with business accounts, the location of the business.
    pub business_location: Option<BusinessLocation>,

    /// For private chats with business accounts, the opening hours of the
    /// business.
    pub business_opening_hours: Option<BusinessOpeningHours>,

    /// For private chats, the TON wallet card of the user, which is shown on
    /// their profile page.
    pub ton_wallet_card: Option<TonWalletCard>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum ChatFullInfoPublicKind {
    Channel(ChatFullInfoPublicChannel),
    Group(ChatFullInfoPublicGroup),
    Supergroup(Box<ChatFullInfoPublicSupergroup>),
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatFullInfoPublicChannel {
    /// A username, for private chats, supergroups and channels if available.
    pub username: Option<String>,

    /// Unique identifier for the linked chat, i.e. the discussion group
    /// identifier for a channel and vice versa.
    // SMELL: TBA uses here Integer instead of ChatId so we do that too :c
    pub linked_chat_id: Option<i64>,

    /// `true`, if paid media messages can be sent or forwarded to the channel
    /// chat. The field is available only for channel chats.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_send_paid_media: bool,
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatFullInfoPublicGroup {
    /// A default chat member permissions, for groups and supergroups.
    pub permissions: Option<ChatPermissions>,
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatFullInfoPublicSupergroup {
    /// A username, for private chats, supergroups and channels if
    /// available.
    pub username: Option<String>,

    /// If non-empty, the list of all active chat usernames; for private chats,
    /// supergroups and channels.
    pub active_usernames: Option<Vec<String>>,

    /// `true`, if the supergroup chat is a forum (has topics enabled).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_forum: bool,

    /// `true`, if the chat is the direct messages chat of a channel
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_direct_messages: bool,

    /// Information about the corresponding channel chat; for direct messages
    /// chats only
    pub parent_chat: Option<Chat>,

    /// For supergroups, name of group sticker set.
    pub sticker_set_name: Option<String>,

    /// `true`, if the bot can change the group sticker set.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_set_sticker_set: bool,

    /// For supergroups, the name of the group's custom emoji sticker set.
    /// Custom emoji from this set can be used by all users and bots in the
    /// group.
    pub custom_emoji_sticker_set_name: Option<String>,

    /// A default chat member permissions, for groups and supergroups.
    pub permissions: Option<ChatPermissions>,

    /// For supergroups, the minimum allowed delay between consecutive messages
    /// sent by each unprivileged user.
    pub slow_mode_delay: Option<Seconds>,

    /// For supergroups, the minimum number of boosts that a non-administrator
    /// user needs to add in order to ignore slow mode and chat permissions.
    pub unrestrict_boost_count: Option<u16>,

    /// Unique identifier for the linked chat, i.e. the discussion group
    /// identifier for a channel and vice versa.
    pub linked_chat_id: Option<i64>,

    /// The location to which the supergroup is connected.
    pub location: Option<ChatLocation>,

    /// `true`, if users need to join the supergroup before they can send
    /// messages.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub join_to_send_messages: bool,

    /// `true`, if all users directly joining the supergroup without using an
    /// invite link need to be approved by supergroup administrators.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub join_by_request: bool,
}

impl ChatFullInfo {
    #[must_use]
    pub fn is_private(&self) -> bool {
        matches!(self.kind, ChatFullInfoKind::Private(_))
    }

    /// Note that Group and Supergroup are two similar but still different types
    /// of chat groups! Use [`is_group_chat`] to check if it's any kind of group
    /// chat.
    ///
    /// See [blog post](https://telegram.org/blog/supergroups#supergroups)
    ///
    /// [`is_group_chat`]: Self::is_group_chat
    #[must_use]
    pub fn is_group(&self) -> bool {
        if let ChatFullInfoKind::Public(chat_pub) = &self.kind {
            matches!(**chat_pub, ChatFullInfoPublic { kind: ChatFullInfoPublicKind::Group(_), .. })
        } else {
            false
        }
    }

    /// Note that Group and Supergroup are two similar but still different types
    /// of chat groups! Use [`is_group_chat`] to check if it's any kind of group
    /// chat.
    ///
    /// See [blog post](https://telegram.org/blog/supergroups#supergroups)
    ///
    /// [`is_group_chat`]: Self::is_group_chat
    #[must_use]
    pub fn is_supergroup(&self) -> bool {
        if let ChatFullInfoKind::Public(chat_pub) = &self.kind {
            matches!(
                **chat_pub,
                ChatFullInfoPublic { kind: ChatFullInfoPublicKind::Supergroup(_), .. }
            )
        } else {
            false
        }
    }

    #[must_use]
    pub fn is_channel(&self) -> bool {
        if let ChatFullInfoKind::Public(chat_pub) = &self.kind {
            matches!(
                **chat_pub,
                ChatFullInfoPublic { kind: ChatFullInfoPublicKind::Channel(_), .. }
            )
        } else {
            false
        }
    }

    #[must_use]
    pub fn is_chat(&self) -> bool {
        self.is_private() || self.is_group() || self.is_supergroup()
    }

    #[must_use]
    pub fn is_group_chat(&self) -> bool {
        self.is_group() || self.is_supergroup()
    }
}

/// Getters
impl ChatFullInfo {
    /// A title, for supergroups, channels and group chats.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => this.title.as_deref(),
            _ => None,
        }
    }

    /// A username, for private chats, supergroups and channels if available.
    #[must_use]
    pub fn username(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => match &this.kind {
                ChatFullInfoPublicKind::Channel(ChatFullInfoPublicChannel { username, .. }) => {
                    username.as_deref()
                }
                ChatFullInfoPublicKind::Supergroup(chat_full_info_public_supergroup) => {
                    chat_full_info_public_supergroup.username.as_deref()
                }
                ChatFullInfoPublicKind::Group(_) => None,
            },
            ChatFullInfoKind::Private(this) => this.username.as_deref(),
        }
    }

    /// Unique identifier for the linked chat, i.e. the discussion group
    /// identifier for a channel and vice versa.
    #[must_use]
    pub fn linked_chat_id(&self) -> Option<i64> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => match &this.kind {
                ChatFullInfoPublicKind::Channel(ChatFullInfoPublicChannel {
                    linked_chat_id,
                    ..
                }) => *linked_chat_id,
                ChatFullInfoPublicKind::Supergroup(chat_full_info_public_supergroup) => {
                    chat_full_info_public_supergroup.linked_chat_id
                }
                ChatFullInfoPublicKind::Group(_) => None,
            },
            _ => None,
        }
    }

    /// A default chat member permissions, for groups and supergroups.
    #[must_use]
    pub fn permissions(&self) -> Option<ChatPermissions> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Group(ChatFullInfoPublicGroup { permissions }) =
                &this.kind
            {
                return permissions.clone();
            } else if let ChatFullInfoPublicKind::Supergroup(chat_full_info_public_supergroup) =
                &this.kind
            {
                return chat_full_info_public_supergroup.permissions.clone();
            }
        }

        None
    }

    /// For supergroups, name of group sticker set.
    #[must_use]
    pub fn sticker_set_name(&self) -> Option<&str> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.sticker_set_name.as_deref();
            }
        }

        None
    }

    /// `true`, if the bot can change the group sticker set.
    #[must_use]
    pub fn can_set_sticker_set(&self) -> bool {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.can_set_sticker_set;
            }
        }

        false
    }

    /// For supergroups, the name of the group's custom emoji sticker set.
    /// Custom emoji from this set can be used by all users and bots in the
    /// group.
    #[must_use]
    pub fn custom_emoji_sticker_set_name(&self) -> Option<&str> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.custom_emoji_sticker_set_name.as_deref();
            }
        }

        None
    }

    /// The minimum allowed delay between consecutive messages sent by each
    /// unpriviledged user.
    #[must_use]
    pub fn slow_mode_delay(&self) -> Option<Seconds> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.slow_mode_delay;
            }
        }

        None
    }

    /// Unique identifier for the linked chat, i.e. the discussion group
    /// identifier for a channel and vice versa.
    #[must_use]
    pub fn unrestrict_boost_count(&self) -> Option<u16> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.unrestrict_boost_count;
            }
        }

        None
    }

    /// The location to which the supergroup is connected.
    #[must_use]
    pub fn location(&self) -> Option<&ChatLocation> {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.location.as_ref();
            }
        }

        None
    }

    /// `true`, if users need to join the supergroup before they can send
    /// messages.
    #[must_use]
    pub fn join_to_send_messages(&self) -> bool {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.join_to_send_messages;
            }
        }

        false
    }

    /// `true`, if all users directly joining the supergroup need to be approved
    /// by supergroup administrators.
    #[must_use]
    pub fn join_by_request(&self) -> bool {
        if let ChatFullInfoKind::Public(this) = &self.kind {
            if let ChatFullInfoPublicKind::Supergroup(this) = &this.kind {
                return this.join_by_request;
            }
        }

        false
    }

    /// A description, for groups, supergroups and channel chats.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => this.description.as_deref(),
            _ => None,
        }
    }

    /// A chat invite link, for groups, supergroups and channel chats. Each
    /// administrator in a chat generates their own invite links, so the
    /// bot must first generate the link using
    /// [`ExportChatInviteLink`].
    ///
    /// [`ExportChatInviteLink`]:
    /// crate::payloads::ExportChatInviteLink
    #[must_use]
    pub fn invite_link(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => this.invite_link.as_deref(),
            _ => None,
        }
    }

    /// `true`, if messages from the chat can't be forwarded to other chats.
    #[must_use]
    pub fn has_protected_content(&self) -> bool {
        match &self.kind {
            ChatFullInfoKind::Public(this) => this.has_protected_content,
            _ => false,
        }
    }

    /// List of available reactions allowed in the chat. If omitted, then all
    /// emoji reactions are allowed.
    #[must_use]
    pub fn available_reactions(&self) -> Option<&[ReactionType]> {
        match &self.kind {
            ChatFullInfoKind::Public(this) => this.available_reactions.as_deref(),
            _ => None,
        }
    }

    /// A first name of the other party in a private chat.
    #[must_use]
    pub fn first_name(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.first_name.as_deref(),
            _ => None,
        }
    }

    /// A last name of the other party in a private chat.
    #[must_use]
    pub fn last_name(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.last_name.as_deref(),
            _ => None,
        }
    }

    /// Bio of the other party in a private chat.
    #[must_use]
    pub fn bio(&self) -> Option<&str> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.bio.as_deref(),
            _ => None,
        }
    }

    /// `true`, if privacy settings of the other party in the private chat
    /// allows to use tg://user?id=<user_id> links only in chats with the
    /// user.
    #[must_use]
    pub fn has_private_forwards(&self) -> bool {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.has_private_forwards,
            _ => false,
        }
    }

    /// For private chats, the rating of the user if any.
    #[must_use]
    pub fn rating(&self) -> Option<UserRating> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.rating,
            _ => None,
        }
    }

    /// For private chats, the first audio added to the profile of the user.
    #[must_use]
    pub fn first_profile_audio(&self) -> Option<&Audio> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.first_profile_audio.as_ref(),
            _ => None,
        }
    }

    /// For private chats, the TON wallet card of the user, which is shown on
    /// their profile page.
    #[must_use]
    pub fn ton_wallet_card(&self) -> Option<&TonWalletCard> {
        match &self.kind {
            ChatFullInfoKind::Private(this) => this.ton_wallet_card.as_ref(),
            _ => None,
        }
    }

    /// Returns all users that are "contained" in this `Chat`
    /// structure.
    ///
    /// This might be useful to track information about users.
    ///
    /// Note that this function can return duplicate users.
    pub fn mentioned_users(&self) -> impl Iterator<Item = &User> {
        crate::util::flatten(self.pinned_message.as_ref().map(|m| m.mentioned_users()))
            .chain(self.guard_bot.as_ref())
    }
}

mod serde_helper {
    use crate::types::{
        Audio, Birthdate, BusinessIntro, BusinessLocation, BusinessOpeningHours, Chat,
        TonWalletCard, UserRating,
    };
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    #[cfg_attr(test, derive(schemars::JsonSchema))]
    #[serde(rename_all = "snake_case")]
    enum Type {
        Private,
    }

    #[serde_with::skip_serializing_none]
    #[derive(Serialize, Deserialize)]
    #[cfg_attr(test, derive(schemars::JsonSchema))]
    pub(super) struct ChatPrivateFullInfo {
        /// A dummy field. Used to ensure that the `type` field is equal to
        /// `private`.
        r#type: Type,

        username: Option<String>,
        first_name: Option<String>,
        last_name: Option<String>,
        bio: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_private_forwards: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_restricted_voice_and_video_messages: bool,
        personal_chat: Option<Box<Chat>>,
        birthdate: Option<Birthdate>,
        rating: Option<UserRating>,
        first_profile_audio: Option<Audio>,
        business_intro: Option<BusinessIntro>,
        business_location: Option<BusinessLocation>,
        business_opening_hours: Option<BusinessOpeningHours>,
        ton_wallet_card: Option<TonWalletCard>,
    }

    impl From<ChatPrivateFullInfo> for super::ChatFullInfoPrivate {
        fn from(
            ChatPrivateFullInfo {
                r#type: _,
                username,
                first_name,
                last_name,
                bio,
                has_private_forwards,
                has_restricted_voice_and_video_messages,
                personal_chat,
                birthdate,
                rating,
                first_profile_audio,
                business_intro,
                business_location,
                business_opening_hours,
                ton_wallet_card,
            }: ChatPrivateFullInfo,
        ) -> Self {
            Self {
                username,
                first_name,
                last_name,
                bio,
                has_private_forwards,
                has_restricted_voice_and_video_messages,
                personal_chat,
                birthdate,
                rating,
                first_profile_audio,
                business_intro,
                business_location,
                business_opening_hours,
                ton_wallet_card,
            }
        }
    }

    impl From<super::ChatFullInfoPrivate> for ChatPrivateFullInfo {
        fn from(
            super::ChatFullInfoPrivate {
                username,
                first_name,
                last_name,
                bio,
                has_private_forwards,
                has_restricted_voice_and_video_messages,
                personal_chat,
                birthdate,
                rating,
                first_profile_audio,
                business_intro,
                business_location,
                business_opening_hours,
                ton_wallet_card,
            }: super::ChatFullInfoPrivate,
        ) -> Self {
            Self {
                r#type: Type::Private,
                username,
                first_name,
                last_name,
                bio,
                has_private_forwards,
                has_restricted_voice_and_video_messages,
                personal_chat,
                birthdate,
                rating,
                first_profile_audio,
                business_intro,
                business_location,
                business_opening_hours,
                ton_wallet_card,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, to_string};

    use super::*;

    #[test]
    fn channel_de() {
        let expected = ChatFullInfo {
            id: ChatId(-1),
            kind: ChatFullInfoKind::Public(Box::new(ChatFullInfoPublic {
                title: None,
                kind: ChatFullInfoPublicKind::Channel(ChatFullInfoPublicChannel {
                    username: Some("channel_name".into()),
                    linked_chat_id: None,
                    can_send_paid_media: false,
                }),
                description: None,
                invite_link: None,
                has_protected_content: false,
                available_reactions: Some(vec![ReactionType::Emoji { emoji: "🌭".to_owned() }]),
            })),
            photo: None,
            pinned_message: None,
            message_auto_delete_time: None,
            has_hidden_members: false,
            has_aggressive_anti_spam_enabled: false,
            accepted_gift_types: AcceptedGiftTypes {
                unlimited_gifts: true,
                limited_gifts: true,
                unique_gifts: true,
                premium_subscription: true,
                gifts_from_channels: false,
            },
            accent_color_id: 0,
            background_custom_emoji_id: None,
            profile_accent_color_id: None,
            profile_background_custom_emoji_id: None,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: DateTime::from_timestamp(1720708004, 0),
            has_visible_history: false,
            max_reaction_count: 0,
            unique_gift_colors: None,
            paid_message_star_count: None,
            guard_bot: None,
            community: None,
            share_theme: None,
        };
        let actual = from_str(
            r#"{
                "id": -1,
                "type": "channel",
                "username": "channel_name",
                "available_reactions": [
                    {
                        "type": "emoji",
                        "emoji": "🌭"
                    }
                ],
                "emoji_status_expiration_date": 1720708004,
                "max_reaction_count": 0,
                "accepted_gift_types": {
                    "unlimited_gifts": true,
                    "limited_gifts": true,
                    "unique_gifts": true,
                    "premium_subscription": true
                }
            }"#,
        )
        .unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn private_chat_de() {
        let chat = ChatFullInfo {
            id: ChatId(0),
            kind: ChatFullInfoKind::Private(Box::new(ChatFullInfoPrivate {
                username: Some("username".into()),
                first_name: Some("Anon".into()),
                last_name: None,
                bio: None,
                has_private_forwards: false,
                has_restricted_voice_and_video_messages: false,
                personal_chat: None,
                birthdate: None,
                rating: None,
                first_profile_audio: None,
                business_intro: None,
                business_location: None,
                business_opening_hours: None,
                ton_wallet_card: None,
            })),
            photo: None,
            pinned_message: None,
            message_auto_delete_time: None,
            has_hidden_members: false,
            has_aggressive_anti_spam_enabled: false,
            accepted_gift_types: AcceptedGiftTypes {
                unlimited_gifts: true,
                limited_gifts: true,
                unique_gifts: true,
                premium_subscription: true,
                gifts_from_channels: false,
            },
            accent_color_id: 0,
            background_custom_emoji_id: None,
            profile_accent_color_id: None,
            profile_background_custom_emoji_id: None,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: DateTime::from_timestamp(1720708004, 0),
            has_visible_history: false,
            max_reaction_count: 0,
            unique_gift_colors: None,
            paid_message_star_count: None,
            guard_bot: None,
            community: None,
            share_theme: None,
        };
        eprintln!("{}", to_string(&chat).unwrap());
        assert_eq!(
            chat,
            from_str(
                r#"{
                    "id": 0,
                    "type": "private",
                    "username": "username",
                    "first_name": "Anon",
                    "emoji_status_expiration_date": 1720708004,
                    "max_reaction_count": 0,
                    "accepted_gift_types": {
                        "unlimited_gifts": true,
                        "limited_gifts": true,
                        "unique_gifts": true,
                        "premium_subscription": true
                    }
                }"#
            )
            .unwrap()
        );
    }

    #[test]
    fn private_roundtrip() {
        let chat = ChatFullInfo {
            id: ChatId(0),
            kind: ChatFullInfoKind::Private(Box::new(ChatFullInfoPrivate {
                username: Some("username".into()),
                first_name: Some("Anon".into()),
                last_name: None,
                bio: None,
                has_private_forwards: false,
                has_restricted_voice_and_video_messages: false,
                personal_chat: None,
                birthdate: None,
                rating: None,
                first_profile_audio: None,
                business_intro: None,
                business_location: None,
                business_opening_hours: None,
                ton_wallet_card: None,
            })),
            photo: None,
            pinned_message: None,
            message_auto_delete_time: None,
            has_hidden_members: false,
            has_aggressive_anti_spam_enabled: false,
            accepted_gift_types: AcceptedGiftTypes {
                unlimited_gifts: true,
                limited_gifts: true,
                unique_gifts: true,
                premium_subscription: true,
                gifts_from_channels: false,
            },
            accent_color_id: 0,
            background_custom_emoji_id: None,
            profile_accent_color_id: None,
            profile_background_custom_emoji_id: None,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: None,
            has_visible_history: false,
            max_reaction_count: 0,
            unique_gift_colors: None,
            paid_message_star_count: None,
            guard_bot: None,
            community: None,
            share_theme: None,
        };

        let json = to_string(&chat).unwrap();
        let chat2 = from_str::<ChatFullInfo>(&json).unwrap();

        assert_eq!(chat, chat2);
    }

    #[test]
    fn bot_api_9_3_fields_roundtrip() {
        let json = r#"{
            "id": 12345,
            "type": "private",
            "first_name": "Alice",
            "accent_color_id": 2,
            "max_reaction_count": 11,
            "rating": {
                "level": 4,
                "rating": 2500,
                "current_level_rating": 2000,
                "next_level_rating": 5000
            },
            "unique_gift_colors": {
                "model_custom_emoji_id": "5312536423851630001",
                "symbol_custom_emoji_id": "5312536423851630002",
                "light_theme_main_color": 1118481,
                "light_theme_other_colors": [2236962, 3355443],
                "dark_theme_main_color": 14540253,
                "dark_theme_other_colors": [13421772]
            },
            "paid_message_star_count": 100,
            "accepted_gift_types": {
                "unlimited_gifts": true,
                "limited_gifts": true,
                "unique_gifts": true,
                "premium_subscription": true,
                "gifts_from_channels": true
            }
        }"#;

        let chat: ChatFullInfo = from_str(json).unwrap();
        assert_eq!(chat.rating().map(|r| r.level), Some(4));
        assert_eq!(chat.paid_message_star_count, Some(100));
        assert!(chat.unique_gift_colors.is_some());
        assert!(chat.accepted_gift_types.gifts_from_channels);

        let serialized = to_string(&chat).unwrap();
        let roundtrip: ChatFullInfo = from_str(&serialized).unwrap();
        assert_eq!(chat, roundtrip);
    }

    #[test]
    fn bot_api_9_4_first_profile_audio_roundtrip() {
        let json = r#"{
            "id": 12345,
            "type": "private",
            "first_name": "Alice",
            "accent_color_id": 2,
            "max_reaction_count": 11,
            "first_profile_audio": {
                "file_id": "profile-audio-1",
                "file_unique_id": "uniq-profile-audio-1",
                "file_size": 2048,
                "duration": 95,
                "performer": "Alice",
                "title": "Intro",
                "mime_type": "audio/mpeg"
            },
            "accepted_gift_types": {
                "unlimited_gifts": true,
                "limited_gifts": true,
                "unique_gifts": true,
                "premium_subscription": true,
                "gifts_from_channels": false
            }
        }"#;

        let chat: ChatFullInfo = from_str(json).unwrap();
        assert_eq!(chat.first_profile_audio().and_then(|a| a.title.as_deref()), Some("Intro"));

        let serialized = to_string(&chat).unwrap();
        let roundtrip: ChatFullInfo = from_str(&serialized).unwrap();
        assert_eq!(chat, roundtrip);
    }

    #[test]
    fn bot_api_10_1_guard_bot_roundtrip() {
        let json = r#"{
            "id": -100999,
            "type": "supergroup",
            "title": "Guarded Room",
            "accent_color_id": 1,
            "max_reaction_count": 5,
            "guard_bot": {
                "id": 9001,
                "is_bot": true,
                "first_name": "Guard",
                "username": "GuardBot"
            },
            "accepted_gift_types": {
                "unlimited_gifts": false,
                "limited_gifts": false,
                "unique_gifts": false,
                "premium_subscription": false,
                "gifts_from_channels": false
            }
        }"#;

        let chat: ChatFullInfo = from_str(json).unwrap();
        assert_eq!(chat.guard_bot.as_ref().map(|u| u.id.0), Some(9001));
        let roundtrip: ChatFullInfo = from_str(&to_string(&chat).unwrap()).unwrap();
        assert_eq!(chat, roundtrip);
    }

    #[test]
    fn guard_bot_mentioned_users() {
        let json = r#"{
            "id": -100999,
            "type": "supergroup",
            "title": "Guarded Room",
            "accent_color_id": 1,
            "max_reaction_count": 5,
            "guard_bot": {
                "id": 9001,
                "is_bot": true,
                "first_name": "Guard",
                "username": "GuardBot"
            },
            "accepted_gift_types": {
                "unlimited_gifts": false,
                "limited_gifts": false,
                "unique_gifts": false,
                "premium_subscription": false,
                "gifts_from_channels": false
            }
        }"#;

        let chat: ChatFullInfo = from_str(json).unwrap();
        let mentioned: Vec<_> = chat.mentioned_users().map(|u| u.id.0).collect();
        assert_eq!(mentioned, vec![9001]);
    }

    #[test]
    fn bot_api_10_2_community_roundtrip() {
        let json = r#"{
            "id": -100999,
            "type": "supergroup",
            "title": "Community Chat",
            "accent_color_id": 1,
            "max_reaction_count": 5,
            "community": {
                "id": 9007199254740991,
                "name": "Builders"
            },
            "accepted_gift_types": {
                "unlimited_gifts": false,
                "limited_gifts": false,
                "unique_gifts": false,
                "premium_subscription": false,
                "gifts_from_channels": false
            }
        }"#;

        let chat: ChatFullInfo = from_str(json).unwrap();
        assert_eq!(chat.community.as_ref().map(|c| c.id.0), Some(9_007_199_254_740_991));
        assert_eq!(chat.community.as_ref().map(|c| c.name.as_str()), Some("Builders"));
        let roundtrip: ChatFullInfo = from_str(&to_string(&chat).unwrap()).unwrap();
        assert_eq!(chat, roundtrip);
    }

    #[test]
    fn private_chat_de_wrong_type_field() {
        assert!(from_str::<ChatFullInfo>(r#"{"id":0,"type":"WRONG"}"#).is_err());
    }

    #[test]
    fn bot_api_10_4_share_theme_and_ton_wallet_card() {
        use crate::types::{ChatShareTheme, ChatShareThemeEmoji, EmojiType, EmojiTypeEmoji};

        let private_json = r#"{
            "id": 700,
            "type": "private",
            "accent_color_id": 0,
            "max_reaction_count": 5,
            "accepted_gift_types": {
                "unlimited_gifts": false,
                "limited_gifts": false,
                "unique_gifts": false,
                "premium_subscription": false,
                "gifts_from_channels": false
            },
            "share_theme": {
                "type": "emoji",
                "emojis": [{ "type": "emoji", "emoji": "⚡" }],
                "background_backdrop_id": 3
            },
            "ton_wallet_card": {
                "address": "UQD_ABC",
                "amount": "100",
                "stickers": []
            }
        }"#;
        let full: ChatFullInfo = from_str(private_json).unwrap();
        assert_eq!(
            full.share_theme,
            Some(ChatShareTheme::Emoji(ChatShareThemeEmoji {
                emojis: vec![EmojiType::Emoji(EmojiTypeEmoji { emoji: "⚡".into() })],
                background_backdrop_id: Some(3),
            }))
        );
        assert_eq!(full.ton_wallet_card().unwrap().address, "UQD_ABC");
        let roundtrip: ChatFullInfo = from_str(&to_string(&full).unwrap()).unwrap();
        assert_eq!(roundtrip, full);

        let minimal: ChatFullInfo = from_str(
            r#"{
                "id": 701,
                "type": "private",
                "accent_color_id": 0,
                "max_reaction_count": 5,
                "accepted_gift_types": {
                    "unlimited_gifts": false,
                    "limited_gifts": false,
                    "unique_gifts": false,
                    "premium_subscription": false,
                    "gifts_from_channels": false
                }
            }"#,
        )
        .unwrap();
        assert_eq!(minimal.share_theme, None);
        assert_eq!(minimal.ton_wallet_card(), None);
    }
}
