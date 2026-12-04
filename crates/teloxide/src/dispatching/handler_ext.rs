use crate::{
    dispatching::{
        dialogue::{GetChatId, Storage},
        DpHandlerDescription,
    },
    types::{Me, Message},
    utils::command::BotCommands,
};
use dptree::Handler;

use std::fmt::Debug;

/// Extension methods for working with `dptree` handlers.
pub trait HandlerExt<Output> {
    /// Returns a handler that accepts a parsed command `C`.
    ///
    /// ## Dependency requirements
    ///
    ///  - [`crate::types::Message`]
    ///  - [`crate::types::Me`]
    #[must_use]
    fn filter_command<C>(self) -> Self
    where
        C: BotCommands + Send + Sync + 'static;

    /// Returns a handler that accepts a parsed command `C` if the command
    /// contains a bot mention, for example `/start@my_bot`.
    ///
    /// ## Dependency requirements
    ///
    ///  - [`crate::types::Message`]
    ///  - [`crate::types::Me`]
    #[must_use]
    fn filter_mention_command<C>(self) -> Self
    where
        C: BotCommands + Send + Sync + 'static;

    /// Passes [`Dialogue<D, S>`] and `D` as handler dependencies.
    ///
    /// It does so by the following steps:
    ///
    ///  1. If an incoming update has no chat ID ([`GetChatId::chat_id`] returns
    ///     `None`), the rest of the chain will not be executed. Otherwise,
    ///     passes `Dialogue::new(storage, chat_id)` forwards.
    ///  2. If [`Dialogue::get_or_default`] on the passed dialogue returns `Ok`,
    ///     passes the dialogue state forwards. Otherwise, logs an error and the
    ///     rest of the chain is not executed.
    ///
    /// If `TELOXIDE_DIALOGUE_BEHAVIOUR` environmental variable exists and is
    /// equal to "default", this function will not panic if it can't get the
    /// dialogue (if, for example, the state enum was updated). Setting the
    /// value to "panic" will return the initial behaviour.
    ///
    /// ## Dependency requirements
    ///
    ///  - `Arc<S>`
    ///  - `Upd`
    ///
    /// [`Dialogue<D, S>`]: super::dialogue::Dialogue
    /// [`Dialogue::get_or_default`]: super::dialogue::Dialogue::get_or_default
    #[must_use]
    fn enter_dialogue<Upd, S, D>(self) -> Self
    where
        S: Storage<D> + ?Sized + Send + Sync + 'static,
        <S as Storage<D>>::Error: Debug + Send,
        D: Default + Clone + Send + Sync + 'static,
        Upd: GetChatId + Clone + Send + Sync + 'static;
}

impl<Output> HandlerExt<Output> for Handler<'static, Output, DpHandlerDescription>
where
    Output: Send + Sync + 'static,
{
    fn filter_command<C>(self) -> Self
    where
        C: BotCommands + Send + Sync + 'static,
    {
        self.chain(filter_command::<C, Output>())
    }

    fn filter_mention_command<C>(self) -> Self
    where
        C: BotCommands + Send + Sync + 'static,
    {
        self.chain(filter_mention_command::<C, Output>())
    }

    fn enter_dialogue<Upd, S, D>(self) -> Self
    where
        S: Storage<D> + ?Sized + Send + Sync + 'static,
        <S as Storage<D>>::Error: Debug + Send,
        D: Default + Clone + Send + Sync + 'static,
        Upd: GetChatId + Clone + Send + Sync + 'static,
    {
        self.chain(super::dialogue::enter::<Upd, S, D, Output>())
    }
}

/// Returns a handler that accepts a parsed command `C`.
///
/// A call to this function is the same as `dptree::entry().filter_command()`.
///
/// See [`HandlerExt::filter_command`].
///
/// ## Dependency requirements
///
///  - [`crate::types::Message`]
///  - [`crate::types::Me`]
#[must_use]
pub fn filter_command<C, Output>() -> Handler<'static, Output, DpHandlerDescription>
where
    C: BotCommands + Send + Sync + 'static,
    Output: Send + Sync + 'static,
{
    dptree::filter_map(move |message: Message, me: Me| {
        let text_or_caption = message.text().or_else(|| message.caption())?;
        // Only try `me.all_usernames()` when the leading command token contains
        // `@`. Otherwise parse once with the unmatchable sentinel `"@"`, which
        // keeps both non-commands and bare commands single-pass while also
        // supporting manual `BotCommands` impls that do not return `WrongBotName`.
        let has_mention =
            text_or_caption.split_whitespace().next().is_some_and(|token| token.contains('@'));
        if has_mention {
            me.all_usernames().find_map(|bot_name| C::parse(text_or_caption, bot_name).ok())
        } else {
            C::parse(text_or_caption, "@").ok()
        }
    })
}

/// Returns a handler that accepts a parsed command `C` if the command
/// contains a bot mention, for example `/start@my_bot`.
///
/// A call to this function is the same as
/// `dptree::entry().filter_mention_command()`.
///
/// See [`HandlerExt::filter_mention_command`].
///
/// ## Dependency requirements
///
///  - [`crate::types::Message`]
///  - [`crate::types::Me`]
#[must_use]
pub fn filter_mention_command<C, Output>() -> Handler<'static, Output, DpHandlerDescription>
where
    C: BotCommands + Send + Sync + 'static,
    Output: Send + Sync + 'static,
{
    dptree::filter_map(move |message: Message, me: Me| {
        let text_or_caption = message.text().or_else(|| message.caption())?;
        // A mentioned command must contain `@` in its leading token; skip bare
        // commands and non-commands without calling `C::parse`.
        if !text_or_caption.split_whitespace().next().is_some_and(|token| token.contains('@')) {
            return None;
        }
        // Reject custom `BotCommands` impls that ignore the bot username even
        // when given an unmatchable sentinel `"@"`.
        if C::parse(text_or_caption, "@").is_ok() {
            return None;
        }
        me.all_usernames().find_map(|bot_name| C::parse(text_or_caption, bot_name).ok())
    })
}

#[cfg(test)]
#[cfg(feature = "macros")]
mod tests {
    use crate::{self as teloxide, dispatching::UpdateFilterExt, utils::command::BotCommands};
    use chrono::DateTime;
    use dptree::deps;
    use teloxide_core::types::{
        Chat, ChatId, ChatKind, ChatPrivate, LinkPreviewOptions, Me, MediaKind, MediaText, Message,
        MessageCommon, MessageId, MessageKind, Update, UpdateId, UpdateKind, User, UserId,
    };

    use super::HandlerExt;

    #[derive(BotCommands, Clone)]
    #[command(rename_rule = "lowercase")]
    enum Cmd {
        Test,
    }

    fn make_update(text: String) -> Update {
        let timestamp = 1_569_518_829;
        let date = DateTime::from_timestamp(timestamp, 0).unwrap();
        Update {
            id: UpdateId(326_170_274),
            kind: UpdateKind::Message(Message {
                via_bot: None,
                id: MessageId(5042),
                ephemeral_message_id: None,
                receiver_user: None,
                thread_id: None,
                from: Some(User {
                    id: UserId(109_998_024),
                    is_bot: false,
                    first_name: String::from("Laster"),
                    last_name: None,
                    username: Some(String::from("laster_alex")),
                    language_code: Some(String::from("en")),
                    is_premium: false,
                    added_to_attachment_menu: false,
                }),
                sender_chat: None,
                is_topic_message: false,
                is_paid_post: false,
                suggested_post_info: None,
                sender_business_bot: None,
                sender_tag: None,
                guest_bot_caller_user: None,
                guest_bot_caller_chat: None,
                guest_query_id: None,
                date,
                chat: Chat {
                    id: ChatId(109_998_024),
                    kind: ChatKind::Private(ChatPrivate {
                        username: Some(String::from("Laster")),
                        first_name: Some(String::from("laster_alex")),
                        last_name: None,
                    }),
                },
                direct_messages_topic: None,
                kind: MessageKind::Common(MessageCommon {
                    reply_to_message: None,
                    forward_origin: None,
                    external_reply: None,
                    quote: None,
                    edit_date: None,
                    media_kind: MediaKind::Text(MediaText {
                        text,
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
                    reply_to_checklist_task_id: None,
                    reply_to_poll_option_id: None,
                    reply_to_story: None,
                    sender_boost_count: None,
                    is_from_offline: false,
                    business_connection_id: None,
                }),
            }),
        }
    }

    fn make_me() -> Me {
        Me {
            user: User {
                id: UserId(42),
                is_bot: true,
                first_name: "First".to_owned(),
                last_name: None,
                username: Some("SomethingSomethingBot".to_owned()),
                language_code: None,
                is_premium: false,
                added_to_attachment_menu: false,
            },
            active_usernames: None,
            can_join_groups: false,
            can_read_all_group_messages: false,
            supports_inline_queries: false,
            inline_query_placeholder: None,
            needs_inline_query_location: false,
            can_connect_to_business: false,
            has_main_web_app: false,
            has_topics_enabled: false,
            allows_users_to_create_topics: false,
            has_topic_sidebar: false,
            can_manage_bots: false,
            supports_guest_queries: false,
            supports_join_request_queries: false,
        }
    }

    #[tokio::test]
    async fn test_filter_command() {
        let h = dptree::entry()
            .branch(Update::filter_message().filter_command::<Cmd>().endpoint(|| async {}));
        let me = make_me();

        let update = make_update("/test@".to_owned() + me.username());
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_break());

        let update = make_update("/test@".to_owned() + "SomeOtherBot");
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_continue());

        let update = make_update("/test".to_owned());
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_break());
    }

    #[tokio::test]
    async fn test_filter_mention_command() {
        let h = dptree::entry()
            .branch(Update::filter_message().filter_mention_command::<Cmd>().endpoint(|| async {}));
        let me = make_me();

        let update = make_update("/test@".to_owned() + me.username());
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_break());

        let update = make_update("/test@".to_owned() + "SomeOtherBot");
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_continue());

        let update = make_update("/test".to_owned());
        let result = h.dispatch(deps![update, me.clone()]).await;
        assert!(result.is_continue());
    }

    #[tokio::test]
    async fn test_command_filters_without_main_username() {
        let cmd_handler = dptree::entry()
            .branch(Update::filter_message().filter_command::<Cmd>().endpoint(|| async {}));
        let mention_handler = dptree::entry()
            .branch(Update::filter_message().filter_mention_command::<Cmd>().endpoint(|| async {}));

        let mut me = make_me();
        me.user.username = None;

        let plain = make_update("/test".to_owned());
        assert!(cmd_handler.dispatch(deps![plain.clone(), me.clone()]).await.is_break());
        assert!(mention_handler.dispatch(deps![plain, me.clone()]).await.is_continue());

        let mentioned = make_update("/test@OtherBot".to_owned());
        assert!(cmd_handler.dispatch(deps![mentioned.clone(), me.clone()]).await.is_continue());
        assert!(mention_handler.dispatch(deps![mentioned, me]).await.is_continue());
    }

    #[tokio::test]
    async fn test_command_filters_with_active_usernames() {
        let cmd_handler = dptree::entry()
            .branch(Update::filter_message().filter_command::<Cmd>().endpoint(|| async {}));
        let mention_handler = dptree::entry()
            .branch(Update::filter_message().filter_mention_command::<Cmd>().endpoint(|| async {}));

        let mut me = make_me();
        me.active_usernames = Some(vec!["ActiveFragBot".to_owned()]);

        let alt_mention = make_update("/test@ActiveFragBot".to_owned());
        assert!(cmd_handler.dispatch(deps![alt_mention.clone(), me.clone()]).await.is_break());
        assert!(mention_handler.dispatch(deps![alt_mention.clone(), me.clone()]).await.is_break());

        me.user.username = None;
        assert!(cmd_handler.dispatch(deps![alt_mention.clone(), me.clone()]).await.is_break());
        assert!(mention_handler.dispatch(deps![alt_mention, me.clone()]).await.is_break());

        let bare = make_update("/test".to_owned());
        assert!(cmd_handler.dispatch(deps![bare.clone(), me.clone()]).await.is_break());
        assert!(mention_handler.dispatch(deps![bare, me.clone()]).await.is_continue());

        for malformed in ["/test@", "/test@@OtherBot", "/test@\0"] {
            let update = make_update(malformed.to_owned());
            assert!(cmd_handler.dispatch(deps![update.clone(), me.clone()]).await.is_continue());
            assert!(mention_handler.dispatch(deps![update, me.clone()]).await.is_continue());
        }
    }

    #[tokio::test]
    async fn test_command_filters_reject_nul_mention_and_parse_once_for_non_commands() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        use crate::utils::command::{CommandDescriptions, ParseError};
        use teloxide_core::types::BotCommand;

        static PARSE_CALLS: AtomicUsize = AtomicUsize::new(0);

        #[derive(Clone)]
        struct CountingCmd(#[allow(dead_code)] Cmd);

        impl BotCommands for CountingCmd {
            fn parse(s: &str, bot_username: &str) -> Result<Self, ParseError> {
                PARSE_CALLS.fetch_add(1, Ordering::SeqCst);
                Cmd::parse(s, bot_username).map(Self)
            }

            fn descriptions() -> CommandDescriptions<'static> {
                Cmd::descriptions()
            }

            fn bot_commands() -> Vec<BotCommand> {
                Cmd::bot_commands()
            }
        }

        let cmd_handler = dptree::entry()
            .branch(Update::filter_message().filter_command::<CountingCmd>().endpoint(|| async {}));
        let mention_handler = dptree::entry().branch(
            Update::filter_message().filter_mention_command::<CountingCmd>().endpoint(|| async {}),
        );

        let mut me = make_me();
        me.active_usernames = Some(vec!["AltBotOne".to_owned(), "AltBotTwo".to_owned()]);

        // `"/test@\0"` must be rejected by both filters even when usernames are set.
        let nul_mention = make_update("/test@\0".to_owned());
        assert!(cmd_handler.dispatch(deps![nul_mention.clone(), me.clone()]).await.is_continue());
        assert!(mention_handler.dispatch(deps![nul_mention, me.clone()]).await.is_continue());

        // Non-command messages must run `C::parse` only once, regardless of username
        // count.
        let plain_text = make_update("hello world".to_owned());
        PARSE_CALLS.store(0, Ordering::SeqCst);
        assert!(cmd_handler.dispatch(deps![plain_text.clone(), me.clone()]).await.is_continue());
        assert_eq!(PARSE_CALLS.load(Ordering::SeqCst), 1);

        PARSE_CALLS.store(0, Ordering::SeqCst);
        assert!(mention_handler.dispatch(deps![plain_text, me.clone()]).await.is_continue());
        assert_eq!(PARSE_CALLS.load(Ordering::SeqCst), 0);

        // Bare commands also resolve in a single `C::parse` pass (and zero in
        // `filter_mention_command`).
        let bare_cmd = make_update("/test".to_owned());
        PARSE_CALLS.store(0, Ordering::SeqCst);
        assert!(cmd_handler.dispatch(deps![bare_cmd.clone(), me.clone()]).await.is_break());
        assert_eq!(PARSE_CALLS.load(Ordering::SeqCst), 1);

        PARSE_CALLS.store(0, Ordering::SeqCst);
        assert!(mention_handler.dispatch(deps![bare_cmd, me.clone()]).await.is_continue());
        assert_eq!(PARSE_CALLS.load(Ordering::SeqCst), 0);

        // Manual `BotCommands` impls using `parse_command` (mapping `None` to
        // `UnknownCommand` rather than `WrongBotName`) must still match mentions.
        #[derive(Clone)]
        struct ManualCmd;

        impl BotCommands for ManualCmd {
            fn parse(s: &str, bot_username: &str) -> Result<Self, ParseError> {
                match crate::utils::command::parse_command(s, bot_username) {
                    Some(("start", _)) => Ok(Self),
                    _ => Err(ParseError::UnknownCommand(s.to_owned())),
                }
            }

            fn descriptions() -> CommandDescriptions<'static> {
                Cmd::descriptions()
            }

            fn bot_commands() -> Vec<BotCommand> {
                Cmd::bot_commands()
            }
        }

        let manual_cmd_handler = dptree::entry()
            .branch(Update::filter_message().filter_command::<ManualCmd>().endpoint(|| async {}));
        let manual_mention_handler = dptree::entry().branch(
            Update::filter_message().filter_mention_command::<ManualCmd>().endpoint(|| async {}),
        );

        let mentioned_start = make_update("/start@AltBotOne".to_owned());
        assert!(manual_cmd_handler
            .dispatch(deps![mentioned_start.clone(), me.clone()])
            .await
            .is_break());
        assert!(manual_mention_handler
            .dispatch(deps![mentioned_start, me.clone()])
            .await
            .is_break());

        let bare_start = make_update("/start".to_owned());
        assert!(manual_cmd_handler
            .dispatch(deps![bare_start.clone(), me.clone()])
            .await
            .is_break());
        assert!(manual_mention_handler.dispatch(deps![bare_start, me]).await.is_continue());
    }
}
