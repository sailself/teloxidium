#![allow(clippy::large_enum_variant)]
use serde::{de::MapAccess, Deserialize, Serialize, Serializer};
use serde_json::Value;

use crate::types::{
    BotSubscriptionUpdated, BusinessConnection, BusinessMessagesDeleted, CallbackQuery, Chat,
    ChatBoostRemoved, ChatBoostUpdated, ChatJoinRequest, ChatMemberUpdated, ChosenInlineResult,
    InlineQuery, ManagedBotUpdated, Message, MessageGenerationStopped, MessageReactionCountUpdated,
    MessageReactionUpdated, PaidMediaPurchased, Poll, PollAnswer, PreCheckoutQuery,
    SharedWidgetQuery, ShippingQuery, User, WidgetQuery,
};

/// This [object] represents an incoming update.
///
/// [The official docs](https://core.telegram.org/bots/api#update).
///
/// [object]: https://core.telegram.org/bots/api#available-types
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Update {
    /// The update‘s unique identifier. Update identifiers start from a certain
    /// positive number and increase sequentially. This ID becomes especially
    /// handy if you’re using webhooks, since it allows you to ignore
    /// repeated updates or to restore the correct update sequence, should
    /// they get out of order. If there are no new updates for at least a
    /// week, then identifier of the next update will be chosen randomly
    /// instead of sequentially.
    #[serde(rename = "update_id")]
    pub id: UpdateId,

    #[serde(flatten)]
    pub kind: UpdateKind,
}

/// An identifier of a telegram update.
///
/// See [`Update::id`] for more information.
#[derive(Clone, Copy)]
#[derive(Debug)]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct UpdateId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateKind {
    // NB: When adding new variants, don't forget to update
    //     - `AllowedUpdate`
    //     - `Update::user`
    //     - `Update::chat`
    //     - `DpHandlerDescription::full_set`
    //     - `dispatching/filter_ext.rs`
    /// New incoming message of any kind — text, photo, sticker, etc.
    Message(Message),

    /// New version of a message that is known to the bot and was edited.
    EditedMessage(Message),

    /// New incoming channel post of any kind — text, photo, sticker, etc.
    ChannelPost(Message),

    /// New version of a channel post that is known to the bot and was edited.
    EditedChannelPost(Message),

    /// The bot was connected to or disconnected from a business account, or a
    /// user edited an existing connection with the bot
    BusinessConnection(BusinessConnection),

    /// New non-service message from a connected business account
    BusinessMessage(Message),

    /// New version of a message from a connected business account
    EditedBusinessMessage(Message),

    /// Messages were deleted from a connected business account
    DeletedBusinessMessages(BusinessMessagesDeleted),

    /// A reaction to a message was changed by a user. The bot must be an
    /// administrator in the chat and must explicitly specify
    /// [`AllowedUpdate::MessageReaction`] in the list of `allowed_updates`
    /// to receive these updates. The update isn't received for reactions
    /// set by bots.
    ///
    /// [`AllowedUpdate::MessageReaction`]: crate::types::AllowedUpdate::MessageReaction
    MessageReaction(MessageReactionUpdated),

    /// Reactions to a message with anonymous reactions were changed. The bot
    /// must be an administrator in the chat and must explicitly specify
    /// [`AllowedUpdate::MessageReactionCount`] in the list of `allowed_updates`
    /// to receive these updates. The updates are grouped and can be sent
    /// with delay up to a few minutes.
    ///
    /// [`AllowedUpdate::MessageReactionCount`]: crate::types::AllowedUpdate::MessageReactionCount
    MessageReactionCount(MessageReactionCountUpdated),

    /// New incoming [inline] query.
    ///
    /// [inline]: https://core.telegram.org/bots/api#inline-mode
    InlineQuery(InlineQuery),

    /// The result of an [inline] query that was chosen by a user and sent to
    /// their chat partner. Please see our documentation on the [feedback
    /// collecting] for details on how to enable these updates for your bot.
    ///
    /// [inline]: https://core.telegram.org/bots/api#inline-mode
    /// [feedback collecting]: https://core.telegram.org/bots/inline#collecting-feedback
    ChosenInlineResult(ChosenInlineResult),

    /// New incoming callback query.
    CallbackQuery(CallbackQuery),

    /// New incoming query from a widget in a message sent by the bot or via
    /// the bot.
    WidgetQuery(WidgetQuery),

    /// New incoming query from a forwarded message with a shared widget.
    SharedWidgetQuery(SharedWidgetQuery),

    /// New incoming shipping query. Only for invoices with flexible price.
    ShippingQuery(ShippingQuery),

    /// New incoming pre-checkout query. Contains full information about
    /// checkout.
    PreCheckoutQuery(PreCheckoutQuery),

    /// A user purchased paid media with a non-empty payload sent by the bot in
    /// a non-channel chat
    PurchasedPaidMedia(PaidMediaPurchased),

    /// New poll state. Bots receive only updates about stopped polls and
    /// polls, which are sent by the bot.
    Poll(Poll),

    /// A user changed their answer in a non-anonymous poll. Bots receive new
    /// votes only in polls that were sent by the bot itself.
    PollAnswer(PollAnswer),

    /// The bot's chat member status was updated in a chat. For private chats,
    /// this update is received only when the bot is blocked or unblocked by the
    /// user.
    MyChatMember(ChatMemberUpdated),

    /// A chat member's status was updated in a chat. The bot must be an
    /// administrator in the chat and must explicitly specify
    /// [`AllowedUpdate::ChatMember`] in the list of `allowed_updates` to
    /// receive these updates.
    ///
    /// [`AllowedUpdate::ChatMember`]: crate::types::AllowedUpdate::ChatMember
    ChatMember(ChatMemberUpdated),

    /// A request to join the chat has been sent. The bot must have the
    /// can_invite_users administrator right in the chat to receive these
    /// updates.
    ChatJoinRequest(ChatJoinRequest),

    /// A chat boost was added or changed. The bot must be an administrator in
    /// the chat to receive these updates.
    ChatBoost(ChatBoostUpdated),

    /// A boost was removed from a chat. The bot must be an administrator in the
    /// chat to receive these updates.
    RemovedChatBoost(ChatBoostRemoved),

    /// A new bot was created to be managed by the bot, or the token of a
    /// managed bot was changed.
    ManagedBot(ManagedBotUpdated),

    /// New incoming message sent to the bot in guest mode.
    GuestMessage(Message),

    /// A user payment subscription toward the current bot has changed.
    Subscription(BotSubscriptionUpdated),

    /// A user asked the bot to stop the generation of a message.
    StoppedMessageGeneration(MessageGenerationStopped),

    /// An error that happened during deserialization.
    ///
    /// This allows `teloxide` to continue working even if telegram adds a new
    /// kinds of updates.
    ///
    /// **Note that deserialize implementation always returns an empty value**,
    /// teloxide fills in the data when doing deserialization.
    Error(Value),
}

impl Update {
    /// Returns the user that performed the action that caused this update, if
    /// known.
    ///
    /// This is generally the `from` field (except for `PollAnswer` where it's
    /// `user` and `Poll` with `Error` which don't have such field at all).
    #[must_use]
    pub fn from(&self) -> Option<&User> {
        use UpdateKind::*;

        let from = match &self.kind {
            Message(m)
            | EditedMessage(m)
            | ChannelPost(m)
            | EditedChannelPost(m)
            | BusinessMessage(m)
            | EditedBusinessMessage(m)
            | GuestMessage(m) => m.from.as_ref()?,

            BusinessConnection(conn) => &conn.user,

            CallbackQuery(query) => &query.from,
            WidgetQuery(query) => &query.from,
            SharedWidgetQuery(query) => &query.from,
            ChosenInlineResult(chosen) => &chosen.from,
            MessageReaction(reaction) => return reaction.user(),
            InlineQuery(query) => &query.from,
            ShippingQuery(query) => &query.from,
            PreCheckoutQuery(query) => &query.from,
            PurchasedPaidMedia(media) => &media.from,
            PollAnswer(answer) => return answer.voter.user(),

            MyChatMember(m) | ChatMember(m) => &m.from,
            ChatJoinRequest(r) => &r.from,
            ChatBoost(b) => return b.boost.source.user(),
            RemovedChatBoost(b) => return b.source.user(),
            ManagedBot(m) => &m.user,
            Subscription(s) => &s.user,

            MessageReactionCount(_)
            | DeletedBusinessMessages(_)
            | Poll(_)
            | StoppedMessageGeneration(_)
            | Error(_) => return None,
        };

        Some(from)
    }

    /// Returns all users that are "contained" in this `Update` structure.
    ///
    /// This might be useful to track information about users.
    ///
    /// Note that this function may return quite a few users as it scans
    /// replies, pinned messages, message entities, "via bot" fields and more.
    /// Also note that this function can return duplicate users.
    ///
    /// Use [`crate::types::RichMessage::project`] to access users embedded in
    /// rich message content.
    pub fn mentioned_users(&self) -> impl Iterator<Item = &User> {
        use either::Either::{Left as L, Right as R};
        use std::iter::{empty, once};

        //          [root]
        //         /      \
        // left - /        \ - right
        //       /          \
        //      /\          /\
        //     /  \        /  \
        //    /    \      /    \
        //   0     /\    /\    /\
        //        /  \  /  \  /  \
        //       1    2 3  4  5  6
        //
        // 0 = LL
        // 1 = LRL
        // 2 = LRR
        // 3 = RLL
        // 4 = RLR
        // 5 = RRL
        // 6 = RRR

        let i0 = |x| L(L(x));
        let i1 = |x| L(R(L(x)));
        let i2 = |x| L(R(R(x)));
        let i3 = |x| R(L(L(x)));
        let i4 = |x| R(L(R(x)));
        let i5 = |x| R(R(L(x)));
        let i6 = |x| R(R(R(x)));

        match &self.kind {
            UpdateKind::Message(message)
            | UpdateKind::EditedMessage(message)
            | UpdateKind::ChannelPost(message)
            | UpdateKind::EditedChannelPost(message)
            | UpdateKind::BusinessMessage(message)
            | UpdateKind::EditedBusinessMessage(message)
            | UpdateKind::GuestMessage(message) => i0(message.mentioned_users()),

            UpdateKind::MessageReaction(answer) => {
                if let Some(user) = answer.user() {
                    return i1(once(user));
                }
                i5(empty())
            }

            UpdateKind::InlineQuery(query) => i1(once(&query.from)),
            UpdateKind::ChosenInlineResult(query) => i1(once(&query.from)),
            UpdateKind::CallbackQuery(query) => i2(query.mentioned_users()),
            UpdateKind::WidgetQuery(query) => i1(once(&query.from)),
            UpdateKind::SharedWidgetQuery(query) => i1(once(&query.from)),
            UpdateKind::ShippingQuery(query) => i1(once(&query.from)),
            UpdateKind::PreCheckoutQuery(query) => i1(once(&query.from)),
            UpdateKind::PurchasedPaidMedia(media) => i1(once(&media.from)),
            UpdateKind::Poll(poll) => i3(poll.mentioned_users()),

            UpdateKind::PollAnswer(answer) => {
                if let Some(user) = answer.voter.user() {
                    return i1(once(user));
                }
                i5(empty())
            }

            UpdateKind::MyChatMember(member) | UpdateKind::ChatMember(member) => {
                i4(member.mentioned_users())
            }

            UpdateKind::ChatBoost(b) => {
                if let Some(user) = b.boost.source.user() {
                    return i1(once(user));
                }
                i5(empty())
            }
            UpdateKind::RemovedChatBoost(b) => {
                if let Some(user) = b.source.user() {
                    return i1(once(user));
                }
                i5(empty())
            }

            UpdateKind::ManagedBot(m) => i6([&m.user, &m.bot].into_iter()),
            UpdateKind::Subscription(s) => i1(once(&s.user)),

            UpdateKind::ChatJoinRequest(_)
            | UpdateKind::MessageReactionCount(_)
            | UpdateKind::BusinessConnection(_)
            | UpdateKind::DeletedBusinessMessages(_)
            | UpdateKind::StoppedMessageGeneration(_)
            | UpdateKind::Error(_) => i5(empty()),
        }
    }

    /// Returns the chat in which is update has happened, if any.
    #[must_use]
    pub fn chat(&self) -> Option<&Chat> {
        use UpdateKind::*;

        let chat = match &self.kind {
            Message(m)
            | EditedMessage(m)
            | ChannelPost(m)
            | EditedChannelPost(m)
            | BusinessMessage(m)
            | EditedBusinessMessage(m)
            | GuestMessage(m) => &m.chat,
            CallbackQuery(q) => q.message.as_ref()?.chat(),
            WidgetQuery(q) => q.chat.as_ref()?,
            ChatMember(m) => &m.chat,
            MyChatMember(m) => &m.chat,
            ChatJoinRequest(c) => &c.chat,
            MessageReaction(r) => &r.chat,
            MessageReactionCount(r) => &r.chat,
            ChatBoost(b) => &b.chat,
            RemovedChatBoost(b) => &b.chat,
            DeletedBusinessMessages(m) => &m.chat,
            StoppedMessageGeneration(m) => &m.chat,

            InlineQuery(_)
            | BusinessConnection(_)
            | ChosenInlineResult(_)
            | ShippingQuery(_)
            | PreCheckoutQuery(_)
            | PurchasedPaidMedia(_)
            | Poll(_)
            | PollAnswer(_)
            | ManagedBot(_)
            | Subscription(_)
            | SharedWidgetQuery(_)
            | Error(_) => return None,
        };

        Some(chat)
    }
}

impl UpdateId {
    /// Returns the offset for the **next** update that can be used for polling.
    ///
    /// I.e. `self.0 + 1`.
    #[must_use]
    pub fn as_offset(self) -> i32 {
        debug_assert!(self.0 < i32::MAX as u32);

        self.0 as i32 + 1
    }
}

impl<'de> Deserialize<'de> for UpdateKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = UpdateKind;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a map")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let key = map.next_key::<std::borrow::Cow<'de, str>>();

                let this = key
                    .ok()
                    .flatten()
                    .and_then(|key| match key.as_ref() {
                        "message" => map.next_value::<Message>().ok().map(UpdateKind::Message),
                        "edited_message" => {
                            map.next_value::<Message>().ok().map(UpdateKind::EditedMessage)
                        }
                        "channel_post" => {
                            map.next_value::<Message>().ok().map(UpdateKind::ChannelPost)
                        }
                        "edited_channel_post" => {
                            map.next_value::<Message>().ok().map(UpdateKind::EditedChannelPost)
                        }
                        "business_connection" => map
                            .next_value::<BusinessConnection>()
                            .ok()
                            .map(UpdateKind::BusinessConnection),
                        "business_message" => {
                            map.next_value::<Message>().ok().map(UpdateKind::BusinessMessage)
                        }
                        "edited_business_message" => {
                            map.next_value::<Message>().ok().map(UpdateKind::EditedBusinessMessage)
                        }
                        "deleted_business_messages" => map
                            .next_value::<BusinessMessagesDeleted>()
                            .ok()
                            .map(UpdateKind::DeletedBusinessMessages),
                        "message_reaction" => map
                            .next_value::<MessageReactionUpdated>()
                            .ok()
                            .map(UpdateKind::MessageReaction),
                        "message_reaction_count" => map
                            .next_value::<MessageReactionCountUpdated>()
                            .ok()
                            .map(UpdateKind::MessageReactionCount),
                        "inline_query" => {
                            map.next_value::<InlineQuery>().ok().map(UpdateKind::InlineQuery)
                        }
                        "chosen_inline_result" => map
                            .next_value::<ChosenInlineResult>()
                            .ok()
                            .map(UpdateKind::ChosenInlineResult),
                        "callback_query" => {
                            map.next_value::<CallbackQuery>().ok().map(UpdateKind::CallbackQuery)
                        }
                        "widget_query" => {
                            map.next_value::<WidgetQuery>().ok().map(UpdateKind::WidgetQuery)
                        }
                        "shared_widget_query" => map
                            .next_value::<SharedWidgetQuery>()
                            .ok()
                            .map(UpdateKind::SharedWidgetQuery),
                        "shipping_query" => {
                            map.next_value::<ShippingQuery>().ok().map(UpdateKind::ShippingQuery)
                        }
                        "pre_checkout_query" => map
                            .next_value::<PreCheckoutQuery>()
                            .ok()
                            .map(UpdateKind::PreCheckoutQuery),
                        "purchased_paid_media" => map
                            .next_value::<PaidMediaPurchased>()
                            .ok()
                            .map(UpdateKind::PurchasedPaidMedia),
                        "poll" => map.next_value::<Poll>().ok().map(UpdateKind::Poll),
                        "poll_answer" => {
                            map.next_value::<PollAnswer>().ok().map(UpdateKind::PollAnswer)
                        }
                        "my_chat_member" => {
                            map.next_value::<ChatMemberUpdated>().ok().map(UpdateKind::MyChatMember)
                        }
                        "chat_member" => {
                            map.next_value::<ChatMemberUpdated>().ok().map(UpdateKind::ChatMember)
                        }
                        "chat_join_request" => map
                            .next_value::<ChatJoinRequest>()
                            .ok()
                            .map(UpdateKind::ChatJoinRequest),
                        "chat_boost" => {
                            map.next_value::<ChatBoostUpdated>().ok().map(UpdateKind::ChatBoost)
                        }
                        "removed_chat_boost" => map
                            .next_value::<ChatBoostRemoved>()
                            .ok()
                            .map(UpdateKind::RemovedChatBoost),
                        "managed_bot" => {
                            map.next_value::<ManagedBotUpdated>().ok().map(UpdateKind::ManagedBot)
                        }
                        "guest_message" => {
                            map.next_value::<Message>().ok().map(UpdateKind::GuestMessage)
                        }
                        "subscription" => map
                            .next_value::<BotSubscriptionUpdated>()
                            .ok()
                            .map(UpdateKind::Subscription),
                        "stopped_message_generation" => map
                            .next_value::<MessageGenerationStopped>()
                            .ok()
                            .map(UpdateKind::StoppedMessageGeneration),
                        _ => Some(empty_error()),
                    })
                    .unwrap_or_else(empty_error);

                Ok(this)
            }
        }

        stacker::maybe_grow(256 * 1024, 1024 * 1024, || deserializer.deserialize_any(Visitor))
    }
}

impl Serialize for UpdateKind {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let name = "UpdateKind";
        match self {
            UpdateKind::Message(v) => s.serialize_newtype_variant(name, 0, "message", v),
            UpdateKind::EditedMessage(v) => {
                s.serialize_newtype_variant(name, 1, "edited_message", v)
            }
            UpdateKind::ChannelPost(v) => s.serialize_newtype_variant(name, 2, "channel_post", v),
            UpdateKind::EditedChannelPost(v) => {
                s.serialize_newtype_variant(name, 3, "edited_channel_post", v)
            }
            UpdateKind::BusinessConnection(v) => {
                s.serialize_newtype_variant(name, 4, "business_connection", v)
            }
            UpdateKind::BusinessMessage(v) => {
                s.serialize_newtype_variant(name, 5, "business_message", v)
            }
            UpdateKind::EditedBusinessMessage(v) => {
                s.serialize_newtype_variant(name, 6, "edited_business_message", v)
            }
            UpdateKind::DeletedBusinessMessages(v) => {
                s.serialize_newtype_variant(name, 7, "deleted_business_messages", v)
            }
            UpdateKind::MessageReaction(v) => {
                s.serialize_newtype_variant(name, 8, "message_reaction", v)
            }
            UpdateKind::MessageReactionCount(v) => {
                s.serialize_newtype_variant(name, 9, "message_reaction_count", v)
            }
            UpdateKind::InlineQuery(v) => s.serialize_newtype_variant(name, 10, "inline_query", v),
            UpdateKind::ChosenInlineResult(v) => {
                s.serialize_newtype_variant(name, 11, "chosen_inline_result", v)
            }
            UpdateKind::CallbackQuery(v) => {
                s.serialize_newtype_variant(name, 12, "callback_query", v)
            }
            UpdateKind::ShippingQuery(v) => {
                s.serialize_newtype_variant(name, 13, "shipping_query", v)
            }
            UpdateKind::PreCheckoutQuery(v) => {
                s.serialize_newtype_variant(name, 14, "pre_checkout_query", v)
            }
            UpdateKind::PurchasedPaidMedia(v) => {
                s.serialize_newtype_variant(name, 15, "purchased_paid_media", v)
            }
            UpdateKind::Poll(v) => s.serialize_newtype_variant(name, 16, "poll", v),
            UpdateKind::PollAnswer(v) => s.serialize_newtype_variant(name, 17, "poll_answer", v),
            UpdateKind::MyChatMember(v) => {
                s.serialize_newtype_variant(name, 18, "my_chat_member", v)
            }
            UpdateKind::ChatMember(v) => s.serialize_newtype_variant(name, 19, "chat_member", v),
            UpdateKind::ChatJoinRequest(v) => {
                s.serialize_newtype_variant(name, 20, "chat_join_request", v)
            }
            UpdateKind::ChatBoost(v) => s.serialize_newtype_variant(name, 21, "chat_boost", v),
            UpdateKind::RemovedChatBoost(v) => {
                s.serialize_newtype_variant(name, 22, "removed_chat_boost", v)
            }
            UpdateKind::ManagedBot(v) => s.serialize_newtype_variant(name, 23, "managed_bot", v),
            UpdateKind::GuestMessage(v) => {
                s.serialize_newtype_variant(name, 24, "guest_message", v)
            }
            UpdateKind::Subscription(v) => s.serialize_newtype_variant(name, 25, "subscription", v),
            UpdateKind::StoppedMessageGeneration(v) => {
                s.serialize_newtype_variant(name, 26, "stopped_message_generation", v)
            }
            UpdateKind::WidgetQuery(v) => s.serialize_newtype_variant(name, 27, "widget_query", v),
            UpdateKind::SharedWidgetQuery(v) => {
                s.serialize_newtype_variant(name, 28, "shared_widget_query", v)
            }
            UpdateKind::Error(v) => v.serialize(s),
        }
    }
}

fn empty_error() -> UpdateKind {
    UpdateKind::Error(Value::Object(<_>::default()))
}

#[cfg(test)]
mod test {
    use crate::types::{
        BoostId, Chat, ChatBoost, ChatBoostRemoved, ChatBoostSource, ChatBoostSourcePremium,
        ChatBoostUpdated, ChatId, ChatKind, ChatPrivate, ChatPublic, LinkPreviewOptions,
        MaybeAnonymousUser, MediaKind, MediaText, Message, MessageCommon, MessageId, MessageKind,
        MessageReactionCountUpdated, MessageReactionUpdated, PublicChatChannel, PublicChatKind,
        PublicChatSupergroup, ReactionCount, ReactionType, Update, UpdateId, UpdateKind, User,
        UserId,
    };

    use chrono::DateTime;
    use pretty_assertions::assert_eq;

    // TODO: more tests for deserialization
    #[test]
    fn message() {
        let timestamp = 1_569_518_342;
        let date = DateTime::from_timestamp(timestamp, 0).unwrap();

        let json = r#"{
            "update_id":892252934,
            "message":{
                "message_id":6557,
                "from":{
                    "id":218485655,
                    "is_bot": false,
                    "first_name":"Waffle",
                    "username":"WaffleLapkin",
                    "language_code":"en"
                },
                "chat":{
                    "id":218485655,
                    "first_name":"Waffle",
                    "username":"WaffleLapkin",
                    "type":"private"
                },
               "date":1569518342,
               "text":"hello there",
               "link_preview_options":{"is_disabled":true}
            }
        }"#;

        let expected = Update {
            id: UpdateId(892_252_934),
            kind: UpdateKind::Message(Message {
                via_bot: None,
                id: MessageId(6557),
                ephemeral_message_id: None,
                receiver_user: None,
                thread_id: None,
                from: Some(User {
                    id: UserId(218_485_655),
                    is_bot: false,
                    first_name: String::from("Waffle"),
                    last_name: None,
                    username: Some(String::from("WaffleLapkin")),
                    language_code: Some(String::from("en")),
                    is_premium: false,
                    added_to_attachment_menu: false,
                }),
                sender_chat: None,
                is_topic_message: false,
                is_paid_post: false,
                suggested_post_info: None,
                date,
                chat: Chat {
                    id: ChatId(218_485_655),
                    kind: ChatKind::Private(ChatPrivate {
                        username: Some(String::from("WaffleLapkin")),
                        first_name: Some(String::from("Waffle")),
                        last_name: None,
                    }),
                },
                sender_business_bot: None,
                sender_tag: None,
                guest_bot_caller_user: None,
                guest_bot_caller_chat: None,
                guest_query_id: None,
                direct_messages_topic: None,
                kind: MessageKind::Common(MessageCommon {
                    reply_to_message: None,
                    forward_origin: None,
                    external_reply: None,
                    quote: None,
                    reply_to_checklist_task_id: None,
                    reply_to_poll_option_id: None,
                    reply_to_story: None,
                    sender_boost_count: None,
                    edit_date: None,
                    media_kind: MediaKind::Text(MediaText {
                        text: String::from("hello there"),
                        entities: vec![],
                        link_preview_options: Some(LinkPreviewOptions {
                            is_disabled: true,
                            url: None,
                            prefer_small_media: false,
                            prefer_large_media: false,
                            show_above_text: false,
                        }),
                    }),
                    reply_markup: None,
                    author_signature: None,
                    paid_star_count: None,
                    effect_id: None,
                    is_automatic_forward: false,
                    has_protected_content: false,
                    is_from_offline: false,
                    business_connection_id: None,
                }),
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn issue_1107() {
        let update = r#"{
            "message": {
                "chat": {
                    "id": -1001293752024,
                    "title": "CryptoInside Chat",
                    "type": "supergroup",
                    "username": "cryptoinside_talk"
                },
                "date": 1721592028,
                "from": {
                    "first_name": "Wert",
                    "id": 6962620676,
                    "is_bot": false,
                    "username": "WertCrypto"
                },
                "message_id": 134545,
                "story": {
                    "chat": {
                        "id": -1002149282975,
                        "title": "TON Spin",
                        "type": "channel",
                        "username": "TONSpinChannel"
                    },
                    "id": 2
                }
            },
            "update_id": 439432599
        }"#;

        let Update { kind, .. } = serde_json::from_str::<Update>(update).unwrap();
        match kind {
            UpdateKind::Message(_) => {}
            _ => panic!("Expected `Message`"),
        }

        let update = r#"{
            "message": {
                "chat": {
                    "id": -1001293752024,
                    "title": "CryptoInside Chat",
                    "type": "supergroup",
                    "username": "cryptoinside_talk"
                },
                "date": 1721592580,
                "entities": [
                    {
                        "length": 7,
                        "offset": 0,
                        "type": "bot_command"
                    }
                ],
                "from": {
                    "first_name": "the Cable Guy",
                    "id": 5964236329,
                    "is_bot": false,
                    "language_code":"en",
                    "username": "spacewhaleblues"
                },
                "message_id": 134546,
                "message_thread_id": 134545,
                "reply_to_message": {
                    "chat": {
                        "id": -1001293752024,
                        "title": "CryptoInside Chat",
                        "type": "supergroup",
                        "username": "cryptoinside_talk"
                    },
                    "date": 1721592028,
                    "from": {
                        "first_name": "Wert",
                        "id": 6962620676,
                        "is_bot": false,
                        "username": "WertCrypto"
                    },
                    "message_id": 134545,
                    "story": {
                        "chat": {
                            "id": -1002149282975,
                            "title": "TON Spin",
                            "type": "channel",
                            "username": "TONSpinChannel"
                        },
                        "id": 2
                    }
                },
                "text": "/report"
            },
            "update_id": 439432600
        }"#;

        let Update { kind, .. } = serde_json::from_str::<Update>(update).unwrap();
        match kind {
            UpdateKind::Message(_) => {}
            _ => panic!("Expected `Message`"),
        }
    }

    #[test]
    fn de_private_chat_text_message() {
        let text = r#"
  {
    "message": {
      "chat": {
        "first_name": "Hirrolot",
        "id": 408258968,
        "type": "private",
        "username": "hirrolot"
      },
      "date": 1581448857,
      "from": {
        "first_name": "Hirrolot",
        "id": 408258968,
        "is_bot": false,
        "language_code": "en",
        "username": "hirrolot"
      },
      "message_id": 154,
      "text": "4"
    },
    "update_id": 306197398
  }
"#;

        let Update { kind, .. } = serde_json::from_str::<Update>(text).unwrap();
        match kind {
            UpdateKind::Message(_) => {}
            _ => panic!("Expected `Message`"),
        }
    }

    #[test]
    fn pinned_message_works() {
        let json = r#"{
    "message": {
        "chat": {
            "id": -1001276785818,
            "title": "teloxide dev",
            "type": "supergroup",
            "username": "teloxide_dev"
        },
        "date": 1582134655,
        "from": {
            "first_name": "Hirrolot",
            "id": 408258968,
            "is_bot": false,
            "username": "hirrolot"
        },
        "message_id": 20225,
        "pinned_message": {
            "chat": {
                "id": -1001276785818,
                "title": "teloxide dev",
                "type": "supergroup",
                "username": "teloxide_dev"
            },
            "date": 1582134643,
            "from": {
                "first_name": "Hirrolot",
                "id": 408258968,
                "is_bot": false,
                "username": "hirrolot"
            },
            "message_id": 20224,
            "text": "Faster than a bullet"
        }
    },
    "update_id": 845402291
}"#;

        let Update { kind, .. } = serde_json::from_str(json).unwrap();
        match kind {
            UpdateKind::Message(_) => {}
            _ => panic!("Expected `Message`"),
        }
    }

    #[test]
    fn dice_works() {
        let json = r#"
        {
    "message": {
        "chat": {
            "id": -1001276785818,
            "title": "bla bla bla chat",
            "type": "supergroup",
            "username": "teloxide_dev"
        },
        "date": 1596014550,
        "dice": {
            "emoji": "🎲",
            "value": 2
        },
        "from": {
            "first_name": "Hirrolot",
            "id": 408258968,
            "is_bot": false,
            "language_code": "en",
            "username": "hirrolot"
        },
        "message_id": 35410
    },
    "update_id": 573255266
}
        "#;

        let Update { kind, .. } = serde_json::from_str(json).unwrap();
        match kind {
            UpdateKind::Message(_) => {}
            _ => panic!("Expected `Message`"),
        }
    }

    #[test]
    fn new_update_kind_error() {
        let json = r#"{
            "new_update_kind": {"some_field_idk": 1},
            "update_id": 1
        }"#;

        let Update { kind, .. } = serde_json::from_str(json).unwrap();

        match kind {
            // Deserialization failed successfully
            UpdateKind::Error(_) => {}
            _ => panic!("Expected error"),
        }
    }

    #[test]
    fn issue_523() {
        let json = r#"{
            "update_id":0,
            "my_chat_member": {
                "chat":{"id":0,"first_name":"FN","last_name":"LN","username":"UN","type":"private"},
                "from":{"id":0,"is_bot":false,"first_name":"FN","last_name":"LN","username":"UN"},
                "date":1644677726,
                "old_chat_member":{"user":{"id":1,"is_bot":true,"first_name":"bot","username":"unBot"},"status":"member"},
                "new_chat_member":{"user":{"id":1,"is_bot":true,"first_name":"bot","username":"unBot"},"status":"kicked","until_date":0}
            }
        }"#;

        let Update { kind, .. } = serde_json::from_str(json).unwrap();

        match kind {
            UpdateKind::MyChatMember(_) => {}
            _ => panic!("Expected `MyChatMember`"),
        }
    }

    #[test]
    fn message_reaction_updated() {
        let json = r#"
        {
            "update_id": 71651249,
            "message_reaction": {
                "chat": {
                    "id": -1002184233434,
                    "title": "Test",
                    "type": "supergroup"
                },
                "message_id": 35,
                "user": {
                    "id": 1459074222,
                    "is_bot": false,
                    "first_name": "shadowchain",
                    "username": "shdwchn10",
                    "language_code": "en",
                    "is_premium": true
                },
                "date": 1721306082,
                "old_reaction": [],
                "new_reaction": [
                    {
                        "type": "emoji",
                        "emoji": "🌭"
                    }
                ]
            }
        }
        "#;

        let expected = Update {
            id: UpdateId(71651249),
            kind: UpdateKind::MessageReaction(MessageReactionUpdated {
                chat: Chat {
                    id: ChatId(-1002184233434),
                    kind: ChatKind::Public(ChatPublic {
                        title: Some("Test".to_owned()),
                        kind: PublicChatKind::Supergroup(PublicChatSupergroup {
                            username: None,
                            is_forum: false,
                            is_direct_messages: false,
                        }),
                    }),
                },
                message_id: MessageId(35),
                actor: MaybeAnonymousUser::User(User {
                    id: UserId(1459074222),
                    is_bot: false,
                    first_name: "shadowchain".to_owned(),
                    last_name: None,
                    username: Some("shdwchn10".to_owned()),
                    language_code: Some("en".to_owned()),
                    is_premium: true,
                    added_to_attachment_menu: false,
                }),
                date: DateTime::from_timestamp(1721306082, 0).unwrap(),
                old_reaction: vec![],
                new_reaction: vec![ReactionType::Emoji { emoji: "🌭".to_owned() }],
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);

        let json = r#"
        {
            "update_id": 767844136,
            "message_reaction": {
                "chat": {
                    "id": -1002199793788,
                    "title": "тест",
                    "type": "supergroup"
                },
                "message_id": 2,
                "actor_chat": {
                    "id": -1002199793788,
                    "title": "тест",
                    "type": "supergroup"
                },
                "date": 1723798597,
                "old_reaction": [
                    {
                        "type": "emoji",
                        "emoji": "❤"
                    }
                ],
                "new_reaction": []
            }
        }
        "#;
        let chat = Chat {
            id: ChatId(-1002199793788),
            kind: ChatKind::Public(ChatPublic {
                title: Some("тест".to_owned()),
                kind: PublicChatKind::Supergroup(PublicChatSupergroup {
                    username: None,
                    is_forum: false,
                    is_direct_messages: false,
                }),
            }),
        };
        let expected = Update {
            id: UpdateId(767844136),
            kind: UpdateKind::MessageReaction(MessageReactionUpdated {
                chat: chat.clone(),
                message_id: MessageId(2),
                actor: MaybeAnonymousUser::Chat(chat),
                date: DateTime::from_timestamp(1723798597, 0).unwrap(),
                old_reaction: vec![ReactionType::Emoji { emoji: "❤".to_owned() }],
                new_reaction: vec![],
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn message_reaction_count_updated() {
        let json = r#"
        {
            "update_id": 71651251,
            "message_reaction_count": {
                "chat": {
                    "id": -1002236736395,
                    "title": "Test",
                    "type": "channel"
                },
                "message_id": 36,
                "date": 1721306391,
                "reactions": [
                    {
                        "type": {
                            "type": "emoji",
                            "emoji": "🗿"
                        },
                        "total_count": 2
                    },
                    {
                        "type": {
                            "type": "emoji",
                            "emoji": "🌭"
                        },
                        "total_count": 1
                    }
                ]
            }
        }
        "#;

        let expected = Update {
            id: UpdateId(71651251),
            kind: UpdateKind::MessageReactionCount(MessageReactionCountUpdated {
                chat: Chat {
                    id: ChatId(-1002236736395),
                    kind: ChatKind::Public(ChatPublic {
                        title: Some("Test".to_owned()),
                        kind: PublicChatKind::Channel(PublicChatChannel { username: None }),
                    }),
                },
                message_id: MessageId(36),
                date: DateTime::from_timestamp(1721306391, 0).unwrap(),
                reactions: vec![
                    ReactionCount {
                        r#type: ReactionType::Emoji { emoji: "🗿".to_owned() },
                        total_count: 2,
                    },
                    ReactionCount {
                        r#type: ReactionType::Emoji { emoji: "🌭".to_owned() },
                        total_count: 1,
                    },
                ],
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn chat_boost_updated() {
        let json = r#"
        {
            "update_id": 71651297,
            "chat_boost": {
                "chat": {
                    "id": -1002236736395,
                    "title": "Test",
                    "type": "channel"
                },
                "boost": {
                    "boost_id": "4506e1b7e866e33fcbde78fe1746ec3a",
                    "add_date": 1721399621,
                    "expiration_date": 1745088963,
                    "source": {
                        "source": "premium",
                        "user": {
                            "id": 1459074222,
                            "is_bot": false,
                            "first_name": "shadowchain",
                            "username": "shdwchn10",
                            "language_code": "en",
                            "is_premium": true
                        }
                    }
                }
            }
        }
        "#;

        let expected = Update {
            id: UpdateId(71651297),
            kind: UpdateKind::ChatBoost(ChatBoostUpdated {
                chat: Chat {
                    id: ChatId(-1002236736395),
                    kind: ChatKind::Public(ChatPublic {
                        title: Some("Test".to_owned()),
                        kind: PublicChatKind::Channel(PublicChatChannel { username: None }),
                    }),
                },
                boost: ChatBoost {
                    boost_id: BoostId("4506e1b7e866e33fcbde78fe1746ec3a".to_owned()),
                    add_date: DateTime::from_timestamp(1721399621, 0).unwrap(),
                    expiration_date: DateTime::from_timestamp(1745088963, 0).unwrap(),
                    source: ChatBoostSource::Premium(ChatBoostSourcePremium {
                        user: User {
                            id: UserId(1459074222),
                            is_bot: false,
                            first_name: "shadowchain".to_owned(),
                            last_name: None,
                            username: Some("shdwchn10".to_owned()),
                            language_code: Some("en".to_owned()),
                            is_premium: true,
                            added_to_attachment_menu: false,
                        },
                    }),
                },
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn chat_boost_removed() {
        let json = r#"
        {
            "update_id": 71651297,
            "removed_chat_boost": {
                "chat": {
                    "id": -1002236736395,
                    "title": "Test",
                    "type": "channel"
                },
                "boost_id": "4506e1b7e866e33fcbde78fe1746ec3a",
                "remove_date": 1721999621,
                "source": {
                    "source": "premium",
                    "user": {
                        "id": 1459074222,
                        "is_bot": false,
                        "first_name": "shadowchain",
                        "username": "shdwchn10",
                        "language_code": "en",
                        "is_premium": true
                    }
                }
            }
        }
        "#;

        let expected = Update {
            id: UpdateId(71651297),
            kind: UpdateKind::RemovedChatBoost(ChatBoostRemoved {
                chat: Chat {
                    id: ChatId(-1002236736395),
                    kind: ChatKind::Public(ChatPublic {
                        title: Some("Test".to_owned()),
                        kind: PublicChatKind::Channel(PublicChatChannel { username: None }),
                    }),
                },
                boost_id: BoostId("4506e1b7e866e33fcbde78fe1746ec3a".to_owned()),
                remove_date: DateTime::from_timestamp(1721999621, 0).unwrap(),
                source: ChatBoostSource::Premium(ChatBoostSourcePremium {
                    user: User {
                        id: UserId(1459074222),
                        is_bot: false,
                        first_name: "shadowchain".to_owned(),
                        last_name: None,
                        username: Some("shdwchn10".to_owned()),
                        language_code: Some("en".to_owned()),
                        is_premium: true,
                        added_to_attachment_menu: false,
                    },
                }),
            }),
        };

        let actual = serde_json::from_str::<Update>(json).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn paid_media_purchased_de() {
        let json = r#"
        {
    "purchased_paid_media": {
        "from": {
            "first_name": "Hirrolot",
            "id": 408258968,
            "is_bot": false,
            "language_code": "en",
            "username": "hirrolot"
        },
        "paid_media_payload": "test_payload"
    },
    "update_id": 573255267
}
        "#;

        let Update { kind, .. } = serde_json::from_str(json).unwrap();
        match kind {
            UpdateKind::PurchasedPaidMedia(media) => {
                assert_eq!(media.paid_media_payload, "test_payload");
                assert_eq!(media.from.first_name, "Hirrolot");
            }
            _ => panic!("Expected `PurchasedPaidMedia`"),
        }
    }

    #[test]
    fn video_qualities_large_and_omitted_file_size() {
        let json = r#"{
            "update_id": 777001,
            "message": {
                "message_id": 42,
                "chat": {
                    "id": 1001,
                    "first_name": "Alice",
                    "type": "private"
                },
                "date": 1770600100,
                "video": {
                    "file_id": "main-vid",
                    "file_unique_id": "u-main-vid",
                    "file_size": 1024,
                    "width": 1920,
                    "height": 1080,
                    "duration": 30,
                    "mime_type": "video/mp4",
                    "qualities": [
                        {
                            "file_id": "q-4k",
                            "file_unique_id": "uq-4k",
                            "width": 3840,
                            "height": 2160,
                            "codec": "h265",
                            "file_size": 4294967296
                        },
                        {
                            "file_id": "q-720",
                            "file_unique_id": "uq-720",
                            "width": 1280,
                            "height": 720,
                            "codec": "av01"
                        }
                    ]
                }
            }
        }"#;

        let update: Update = serde_json::from_str(json).unwrap();
        let msg = match &update.kind {
            UpdateKind::Message(msg) => msg,
            other => panic!("Expected `UpdateKind::Message`, got {other:?}"),
        };
        let video = msg.video().expect("Expected `MediaKind::Video`, not `MessageKind::Empty`");
        let qualities = video.qualities.as_deref().expect("Expected video qualities");
        assert_eq!(qualities.len(), 2);
        assert_eq!(qualities[0].file_size, Some(4_294_967_296));
        assert_eq!(qualities[1].file_size, None);
    }

    #[test]
    fn managed_bot_update() {
        let json = r#"{
            "update_id": 888001,
            "managed_bot": {
                "user": {
                    "id": 1001,
                    "is_bot": false,
                    "first_name": "Alice"
                },
                "bot": {
                    "id": 9901,
                    "is_bot": true,
                    "first_name": "Helper",
                    "username": "alice_helper_bot"
                }
            }
        }"#;

        let update: Update = serde_json::from_str(json).unwrap();
        assert_eq!(update.from().map(|u| u.id), Some(UserId(1001)));
        assert!(update.chat().is_none());
        let mentioned: Vec<UserId> = update.mentioned_users().map(|u| u.id).collect();
        assert_eq!(mentioned, vec![UserId(1001), UserId(9901)]);

        let roundtrip: Update =
            serde_json::from_str(&serde_json::to_string(&update).unwrap()).unwrap();
        assert_eq!(update, roundtrip);
    }

    #[test]
    fn guest_message_update() {
        use crate::types::GuestQueryId;

        let json = r#"{
            "update_id": 888002,
            "guest_message": {
                "message_id": 51,
                "from": { "id": 2001, "is_bot": false, "first_name": "GuestSender" },
                "chat": { "id": -100500, "title": "Lounge", "type": "supergroup" },
                "date": 1778200000,
                "guest_query_id": "gq-99",
                "text": "@bot hi"
            }
        }"#;

        let update: Update = serde_json::from_str(json).unwrap();
        assert_eq!(update.from().map(|u| u.id), Some(UserId(2001)));
        assert_eq!(update.chat().map(|c| c.id), Some(ChatId(-100500)));
        let mentioned: Vec<UserId> = update.mentioned_users().map(|u| u.id).collect();
        assert_eq!(mentioned, vec![UserId(2001)]);
        match &update.kind {
            UpdateKind::GuestMessage(msg) => {
                assert_eq!(msg.guest_query_id, Some(GuestQueryId("gq-99".to_owned())));
            }
            other => panic!("expected GuestMessage, got {other:?}"),
        }

        let roundtrip: Update =
            serde_json::from_str(&serde_json::to_string(&update).unwrap()).unwrap();
        assert_eq!(update, roundtrip);
    }

    #[test]
    fn update_parses_via_str_value_and_reader() {
        let json = r#"{
            "update_id": 42,
            "message": {
                "message_id": 1,
                "from": { "id": 7, "is_bot": false, "first_name": "Alice" },
                "chat": { "id": 7, "type": "private", "first_name": "Alice" },
                "date": 1778200000,
                "text": "hello"
            }
        }"#;
        let from_str_u: Update = serde_json::from_str(json).unwrap();
        let val: serde_json::Value = serde_json::from_str(json).unwrap();
        let from_value_u: Update = serde_json::from_value(val).unwrap();
        let from_reader_u: Update = serde_json::from_reader(json.as_bytes()).unwrap();

        assert!(matches!(from_str_u.kind, UpdateKind::Message(_)));
        assert_eq!(from_str_u, from_value_u);
        assert_eq!(from_str_u, from_reader_u);
    }

    #[test]
    fn update_forward_compat_enum_and_entity_matrix() {
        use crate::types::{
            ButtonStyle, InlineKeyboardButtonKind, MessageEntityKind, UniqueGiftModelRarity,
            UniqueGiftOrigin,
        };

        let entities_json = serde_json::json!([
            { "type": "mention", "offset": 0, "length": 1 },
            { "type": "hashtag", "offset": 0, "length": 1 },
            { "type": "cashtag", "offset": 0, "length": 1 },
            { "type": "bot_command", "offset": 0, "length": 1 },
            { "type": "url", "offset": 0, "length": 1 },
            { "type": "email", "offset": 0, "length": 1 },
            { "type": "phone_number", "offset": 0, "length": 1 },
            { "type": "bold", "offset": 0, "length": 1 },
            { "type": "blockquote", "offset": 0, "length": 1 },
            { "type": "expandable_blockquote", "offset": 0, "length": 1 },
            { "type": "italic", "offset": 0, "length": 1 },
            { "type": "underline", "offset": 0, "length": 1 },
            { "type": "strikethrough", "offset": 0, "length": 1 },
            { "type": "spoiler", "offset": 0, "length": 1 },
            { "type": "code", "offset": 0, "length": 1 },
            { "type": "pre", "offset": 0, "length": 1, "language": "rust" },
            { "type": "text_link", "offset": 0, "length": 1, "url": "https://example.com" },
            { "type": "text_mention", "offset": 0, "length": 1, "user": { "id": 1, "is_bot": false, "first_name": "U" } },
            { "type": "custom_emoji", "offset": 0, "length": 1, "custom_emoji_id": "123" },
            { "type": "date_time", "offset": 0, "length": 1, "unix_time": 1778200000, "date_time_format": "r" },
            { "type": "bank_card_number", "offset": 0, "length": 1 },
            { "type": "ton_address", "offset": 0, "length": 1 },
            { "type": "future_entity_kind", "offset": 0, "length": 1, "extra": 42 }
        ]);
        let upd_entities: Update = serde_json::from_str(
            &serde_json::json!({
                "update_id": 1,
                "message": {
                    "message_id": 10,
                    "chat": { "id": 1, "type": "private", "first_name": "A" },
                    "date": 1778200000,
                    "text": "pay",
                    "entities": entities_json,
                    "reply_markup": {
                        "inline_keyboard": [[
                            { "text": "Disabled", "disabled": {} },
                            { "text": "FutureBtn", "future_button": { "x": 1 }, "style": "secondary" }
                        ]]
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let UpdateKind::Message(msg) = upd_entities.kind else { panic!("expected Message") };
        assert_eq!(msg.text(), Some("pay"));
        let parsed_entities = msg.entities().unwrap();
        assert_eq!(parsed_entities.len(), 23);
        assert_eq!(parsed_entities[20].kind, MessageEntityKind::BankCardNumber);
        assert_eq!(parsed_entities[21].kind, MessageEntityKind::TonAddress);
        assert_eq!(
            parsed_entities[22].kind,
            MessageEntityKind::Unknown { kind: "future_entity_kind".to_owned() }
        );
        let row = &msg.reply_markup().unwrap().inline_keyboard[0];
        assert!(matches!(row[0].kind, InlineKeyboardButtonKind::Disabled(_)));
        assert_eq!(row[1].kind, InlineKeyboardButtonKind::Unknown);
        assert_eq!(row[1].style, Some(ButtonStyle::Unknown));

        let gift_upd: Update = serde_json::from_str(
            r#"{
                "update_id": 2,
                "message": {
                    "message_id": 11,
                    "chat": { "id": 1, "type": "private", "first_name": "A" },
                    "date": 1778200000,
                    "unique_gift": {
                        "gift": {
                            "gift_id": "g-1",
                            "base_name": "B",
                            "name": "N",
                            "number": 1,
                            "model": {
                                "name": "M",
                                "sticker": {
                                    "file_id": "s1",
                                    "file_unique_id": "su1",
                                    "width": 512,
                                    "height": 512,
                                    "type": "regular",
                                    "is_animated": false,
                                    "is_video": false,
                                    "needs_repainting": false
                                },
                                "rarity_per_mille": 0,
                                "rarity": "mythic"
                            },
                            "symbol": {
                                "name": "S",
                                "sticker": {
                                    "file_id": "s2",
                                    "file_unique_id": "su2",
                                    "width": 512,
                                    "height": 512,
                                    "type": "regular",
                                    "is_animated": false,
                                    "is_video": false,
                                    "needs_repainting": false
                                },
                                "rarity_per_mille": 10
                            },
                            "backdrop": {
                                "name": "Back",
                                "colors": { "center_color": 0, "edge_color": 0, "symbol_color": 0, "text_color": 0 },
                                "rarity_per_mille": 10
                            }
                        },
                        "origin": "future_origin",
                        "text": "From @friend",
                        "entities": [{
                            "type": "text_mention",
                            "offset": 5,
                            "length": 7,
                            "user": { "id": 999, "is_bot": false, "first_name": "Friend" }
                        }]
                    }
                }
            }"#,
        )
        .unwrap();
        assert_eq!(gift_upd.mentioned_users().map(|u| u.id.0).collect::<Vec<_>>(), [999]);
        let UpdateKind::Message(gift_msg) = gift_upd.kind else { panic!("expected Message") };
        let ug_info = gift_msg.unique_gift_info().expect("expected unique_gift_info");
        assert_eq!(ug_info.origin, UniqueGiftOrigin::Unknown);
        assert_eq!(ug_info.gift.model.rarity, Some(UniqueGiftModelRarity::Unknown));
        assert_eq!(gift_msg.mentioned_users().map(|u| u.id.0).collect::<Vec<_>>(), [999]);
    }

    #[test]
    fn bot_api_10_2_subscription_update() {
        use crate::types::BotSubscriptionState;

        let json = r#"{
            "update_id": 300,
            "subscription": {
                "user": { "id": 42, "is_bot": false, "first_name": "Alice" },
                "invoice_payload": "monthly-pro",
                "state": "active"
            }
        }"#;

        let update: Update = serde_json::from_str(json).unwrap();
        assert!(matches!(
            &update.kind,
            UpdateKind::Subscription(sub)
                if sub.invoice_payload == "monthly-pro"
                    && sub.state == BotSubscriptionState::Active
        ));
        assert_eq!(update.from().map(|u| u.id.0), Some(42));
        assert!(update.chat().is_none());
        assert_eq!(update.mentioned_users().map(|u| u.id.0).collect::<Vec<_>>(), [42]);

        let serialized = serde_json::to_value(&update).unwrap();
        assert_eq!(serialized["subscription"]["state"], "active");
        let roundtrip: Update = serde_json::from_value(serialized).unwrap();
        assert_eq!(update, roundtrip);
    }

    #[test]
    fn bot_api_10_3_stopped_generation_community_joined_and_rich_button_updates() {
        use crate::types::{
            MessageKind, RichMessageButtonKind, RichMessageButtonStyle, RichText, RichTextFormatted,
        };

        let stopped: Update = serde_json::from_str(
            r#"{
                "update_id": 400,
                "stopped_message_generation": {
                    "chat": { "id": 42, "type": "private", "first_name": "Alice" },
                    "message_thread_id": 9,
                    "draft_id": 123
                }
            }"#,
        )
        .unwrap();
        assert!(matches!(
            &stopped.kind,
            UpdateKind::StoppedMessageGeneration(ev)
                if ev.chat.id == ChatId(42)
                    && ev.message_thread_id.map(|t| t.0 .0) == Some(9)
                    && ev.draft_id.0 == 123
        ));
        assert!(stopped.from().is_none());
        assert_eq!(stopped.chat().map(|c| c.id), Some(ChatId(42)));
        assert_eq!(stopped.mentioned_users().count(), 0);
        let stopped_roundtrip: Update =
            serde_json::from_value(serde_json::to_value(&stopped).unwrap()).unwrap();
        assert_eq!(stopped, stopped_roundtrip);

        let joined: Update = serde_json::from_str(
            r#"{
                "update_id": 401,
                "message": {
                    "message_id": 88,
                    "chat": { "id": -100999, "title": "Rust Group", "type": "supergroup" },
                    "date": 1787500000,
                    "community_chat_joined": {
                        "community": { "id": 700, "name": "Rustaceans" }
                    }
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::Message(ref joined_msg) = joined.kind else { panic!("expected Message") };
        assert!(matches!(joined_msg.kind, MessageKind::CommunityChatJoined(_)));
        assert_eq!(joined_msg.community_chat_joined().map(|c| c.community.id.0), Some(700));

        let rich_btn_update: Update = serde_json::from_str(
            r#"{
                "update_id": 402,
                "message": {
                    "message_id": 0,
                    "chat": { "id": -100999, "title": "Rust Group", "type": "supergroup" },
                    "date": 1787500001,
                    "ephemeral_message_id": 7,
                    "receiver_user": { "id": 5, "is_bot": false, "first_name": "Bob" },
                    "rich_message": {
                        "blocks": [{
                            "type": "paragraph",
                            "text": {
                                "type": "button",
                                "button": {
                                    "text": "More",
                                    "style": "link",
                                    "callback_data": "more"
                                }
                            }
                        }]
                    },
                    "reply_markup": {
                        "inline_keyboard": [[{"text": "Locked", "disabled": {}}]],
                        "force_reply": true
                    }
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::Message(ref rm_msg) = rich_btn_update.kind else {
            panic!("expected Message")
        };
        let typed = rm_msg.rich_message().unwrap().blocks_typed().unwrap();
        let crate::types::RichBlock::Paragraph(p) = &typed[0] else { panic!("expected Paragraph") };
        let RichText::Formatted(f) = &p.text else { panic!("expected Formatted") };
        let RichTextFormatted::Button(rb) = f.as_ref() else { panic!("expected Button") };
        assert_eq!(rb.button.style, Some(RichMessageButtonStyle::Link));
        assert_eq!(rb.button.kind, RichMessageButtonKind::CallbackData("more".into()));
        assert!(rm_msg.reply_markup().is_some_and(|m| m.force_reply));
    }

    #[test]
    fn bot_api_10_4_widget_queries_and_messages() {
        use serde_json::from_str;

        use crate::types::{
            AllowedUpdate, PaidMessagesWaived, WidgetId, WidgetQueryId, WidgetQueryType,
        };

        let wq_update: Update = from_str(
            r#"{
                "update_id": 910,
                "widget_query": {
                    "id": "wq-10",
                    "from": { "id": 7, "is_bot": false, "first_name": "Ada" },
                    "chat": { "id": -1001, "title": "Group", "type": "supergroup" },
                    "message_id": 42,
                    "chat_instance": "ci-10",
                    "type": { "type": "data" },
                    "data": "ping",
                    "widget_id": "w-1"
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::WidgetQuery(ref wq) = wq_update.kind else {
            panic!("expected WidgetQuery");
        };
        assert_eq!(wq.id, WidgetQueryId("wq-10".into()));
        assert_eq!(wq.widget_id, Some(WidgetId("w-1".into())));
        assert!(matches!(wq.r#type, WidgetQueryType::Data(_)));
        assert_eq!(wq_update.from().map(|u| u.id), Some(UserId(7)));
        assert_eq!(wq_update.chat().map(|c| c.id), Some(ChatId(-1001)));
        assert!(wq_update.mentioned_users().any(|u| u.id == UserId(7)));
        assert_eq!(
            serde_json::to_value(AllowedUpdate::WidgetQuery).unwrap(),
            serde_json::json!("widget_query")
        );
        assert_eq!(
            serde_json::to_value(AllowedUpdate::SharedWidgetQuery).unwrap(),
            serde_json::json!("shared_widget_query")
        );
        assert_eq!(
            from_str::<Update>(&serde_json::to_string(&wq_update).unwrap()).unwrap(),
            wq_update
        );

        let swq_update: Update = from_str(
            r#"{
                "update_id": 911,
                "shared_widget_query": {
                    "id": "wq-11",
                    "from": { "id": 8, "is_bot": false, "first_name": "Bob" },
                    "type": {
                        "type": "sign_data",
                        "wallet": { "address": "UQD_W", "amount": "0" },
                        "sign_data": "{}"
                    },
                    "data": "sign",
                    "widget_id": "w-shared"
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::SharedWidgetQuery(ref swq) = swq_update.kind else {
            panic!("expected SharedWidgetQuery");
        };
        assert_eq!(swq.widget_id, WidgetId("w-shared".into()));
        assert_eq!(swq_update.from().map(|u| u.id), Some(UserId(8)));
        assert_eq!(swq_update.chat(), None);
        assert_eq!(
            from_str::<Update>(&serde_json::to_string(&swq_update).unwrap()).unwrap(),
            swq_update
        );

        let waived_update: Update = from_str(
            r#"{
                "update_id": 912,
                "message": {
                    "message_id": 5,
                    "chat": { "id": 100, "first_name": "Ada", "type": "private" },
                    "date": 1787600000,
                    "paid_messages_waived": {}
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::Message(ref waived_msg) = waived_update.kind else {
            panic!("expected Message");
        };
        assert_eq!(waived_msg.paid_messages_waived(), Some(&PaidMessagesWaived {}));
    }

    #[test]
    fn bot_api_10_5_bot_invite_and_inline_callback_query() {
        use serde_json::from_str;

        let invite_update: Update = from_str(
            r#"{
                "update_id": 920,
                "message": {
                    "message_id": 15,
                    "from": { "id": 500, "is_bot": false, "first_name": "Guest" },
                    "chat": { "id": 500, "first_name": "Guest", "type": "private" },
                    "date": 1790000000,
                    "write_access_allowed": {
                        "inviter": { "id": 1, "is_bot": false, "first_name": "Owner" }
                    }
                }
            }"#,
        )
        .unwrap();
        let UpdateKind::Message(ref msg) = invite_update.kind else {
            panic!("expected Message");
        };
        assert_eq!(
            msg.write_access_allowed().and_then(|w| w.inviter.as_ref()).map(|u| u.id),
            Some(UserId(1))
        );
        assert!(msg.mentioned_users().any(|u| u.id == UserId(1)));
        assert!(invite_update.mentioned_users().any(|u| u.id == UserId(1)));
        assert_eq!(
            from_str::<Update>(&serde_json::to_string(&invite_update).unwrap()).unwrap(),
            invite_update
        );

        let cb_update: Update = from_str(
            r#"{
                "update_id": 921,
                "callback_query": {
                    "id": "cb-105",
                    "from": { "id": 500, "is_bot": false, "first_name": "Guest" },
                    "inline_message_id": "inl-bot-msg-1",
                    "chat_instance": "ci-105",
                    "data": "clicked"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(cb_update.from().map(|u| u.id), Some(UserId(500)));
        assert_eq!(cb_update.chat(), None);
        assert_eq!(
            from_str::<Update>(&serde_json::to_string(&cb_update).unwrap()).unwrap(),
            cb_update
        );
    }
}
