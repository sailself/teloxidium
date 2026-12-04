use std::ops::Deref;

use serde::{Deserialize, Serialize};

use crate::types::User;

/// Full information about the bot returned by [`GetMe`] ([`BotFullInfo`]).
///
/// [`GetMe`]: crate::payloads::GetMe
/// [the official docs]: https://core.telegram.org/bots/api#botfullinfo
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Me {
    #[serde(flatten)]
    pub user: User,

    /// If non-empty, the list of all active usernames of the bot.
    pub active_usernames: Option<Vec<String>>,

    /// `true`, if the bot can be invited to groups.
    pub can_join_groups: bool,

    /// `true`, if [privacy mode] is disabled for the bot.
    ///
    /// [privacy mode]: https://core.telegram.org/bots#privacy-mode
    pub can_read_all_group_messages: bool,

    /// `true`, if the bot supports guest-mode queries from chats it is not a
    /// member of.
    #[serde(default)]
    pub supports_guest_queries: bool,

    /// `true`, if the bot supports inline queries.
    pub supports_inline_queries: bool,

    /// Placeholder for inline queries, which is shown in the input field after
    /// the bot's username; omitted if the default placeholder is used.
    pub inline_query_placeholder: Option<String>,

    /// `true`, if the bot requests the location of the user with every inline
    /// query.
    #[serde(default)]
    pub needs_inline_query_location: bool,

    /// `true`, if the bot can be connected to a Telegram Business account to
    /// receive its messages.
    #[serde(default)]
    pub can_connect_to_business: bool,

    /// `true`, if the bot has a main Web App.
    pub has_main_web_app: bool,

    /// `true`, if forum topic mode is enabled for the bot in private chats.
    #[serde(default)]
    pub has_topics_enabled: bool,

    /// `true`, if the bot allows users to create and delete topics in private
    /// chats.
    #[serde(default)]
    pub allows_users_to_create_topics: bool,

    /// `true`, if topics in private chats with the bot are shown in a sidebar.
    #[serde(default)]
    pub has_topic_sidebar: bool,

    /// `true`, if the bot can be used to manage other bots.
    #[serde(default)]
    pub can_manage_bots: bool,

    /// `true`, if the bot can act as a guard bot processing chat join request
    /// queries.
    #[serde(default)]
    pub supports_join_request_queries: bool,
}

/// Telegram Bot API 10.5 alias for [`Me`].
///
/// [The official docs](https://core.telegram.org/bots/api#botfullinfo).
pub type BotFullInfo = Me;

impl Me {
    /// Returns the username of the bot.
    ///
    /// Note that since Bot API 9.3 bots with additional active Fragment
    /// usernames can disable their main username. Prefer [`Self::try_username`]
    /// when a bot may lack a main username.
    #[must_use]
    pub fn username(&self) -> &str {
        self.user.username.as_deref().expect("Bots must have usernames")
    }

    /// Returns the username of the bot if set.
    #[must_use]
    pub fn try_username(&self) -> Option<&str> {
        self.user.username.as_deref()
    }

    /// Returns a username mention of this bot.
    ///
    /// Prefer [`Self::try_mention`] when a bot may lack a main username.
    #[must_use]
    pub fn mention(&self) -> String {
        format!("@{}", self.username())
    }

    /// Returns a username mention of this bot if it has a main username.
    #[must_use]
    pub fn try_mention(&self) -> Option<String> {
        self.try_username().map(|username| format!("@{username}"))
    }

    /// Returns an URL that links to this bot in the form of `t.me/<...>`.
    ///
    /// Prefer [`Self::try_tme_url`] when a bot may lack a main username.
    #[must_use]
    pub fn tme_url(&self) -> reqwest::Url {
        format!("https://t.me/{}", self.username()).parse().unwrap()
    }

    /// Returns a URL that links to this bot in the form of `t.me/<...>` if it
    /// has a main username.
    #[must_use]
    pub fn try_tme_url(&self) -> Option<reqwest::Url> {
        self.try_username().and_then(|username| format!("https://t.me/{username}").parse().ok())
    }

    /// Returns all known usernames of the bot (main username first, followed by
    /// case-insensitively unique entries from [`Self::active_usernames`]).
    pub fn all_usernames(&self) -> impl Iterator<Item = &str> {
        let primary = self
            .user
            .username
            .as_deref()
            .map(|u| u.trim_start_matches('@'))
            .filter(|u| !u.is_empty());
        let active = self.active_usernames.as_deref().unwrap_or(&[]);
        let extra = active.iter().enumerate().filter_map(move |(idx, u)| {
            let trimmed = u.trim_start_matches('@');
            let dup_primary = primary.is_some_and(|p| p.eq_ignore_ascii_case(trimmed));
            let dup_earlier = active[..idx]
                .iter()
                .any(|prev| prev.trim_start_matches('@').eq_ignore_ascii_case(trimmed));
            (!trimmed.is_empty() && !dup_primary && !dup_earlier).then_some(trimmed)
        });
        primary.into_iter().chain(extra)
    }

    /// Produces a bot-owner bulk invite link
    /// (`https://t.me/botinvite/<bot_username>`) using the bot's primary
    /// username or first valid active username.
    #[must_use]
    pub fn bot_invite_url(&self) -> Option<reqwest::Url> {
        let username = self
            .all_usernames()
            .find(|u| u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))?;
        reqwest::Url::parse(&format!("https://t.me/botinvite/{username}")).ok()
    }
}

impl Deref for Me {
    type Target = User;

    fn deref(&self) -> &Self::Target {
        &self.user
    }
}

#[cfg(test)]
mod tests {
    use crate::types::{BotFullInfo, Me, User, UserId};

    #[test]
    fn convenience_methods_work() {
        let me: BotFullInfo = Me {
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
            active_usernames: Some(vec![
                "somethingsomethingbot".to_owned(),
                "AltFragBot".to_owned(),
            ]),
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
        };

        assert_eq!(me.username(), "SomethingSomethingBot");
        assert_eq!(me.try_username(), Some("SomethingSomethingBot"));
        assert_eq!(me.mention(), "@SomethingSomethingBot");
        assert_eq!(me.try_mention().as_deref(), Some("@SomethingSomethingBot"));
        assert_eq!(me.tme_url(), "https://t.me/SomethingSomethingBot".parse().unwrap());
        assert_eq!(me.try_tme_url(), Some("https://t.me/SomethingSomethingBot".parse().unwrap()));
        assert_eq!(
            me.all_usernames().collect::<Vec<_>>(),
            vec!["SomethingSomethingBot", "AltFragBot"]
        );
        assert_eq!(
            me.bot_invite_url(),
            Some("https://t.me/botinvite/SomethingSomethingBot".parse().unwrap())
        );

        let mut without_username = me;
        without_username.user.username = None;
        without_username.active_usernames =
            Some(vec!["AltFragBot".to_owned(), "altfragbot".to_owned()]);
        assert_eq!(without_username.try_username(), None);
        assert_eq!(without_username.try_mention(), None);
        assert_eq!(without_username.try_tme_url(), None);
        assert_eq!(without_username.all_usernames().collect::<Vec<_>>(), vec!["AltFragBot"]);
        assert_eq!(
            without_username.bot_invite_url(),
            Some("https://t.me/botinvite/AltFragBot".parse().unwrap())
        );
    }

    #[test]
    fn all_usernames_trims_leading_at_on_primary() {
        let mut me: BotFullInfo = Me {
            user: User {
                id: UserId(42),
                is_bot: true,
                first_name: "First".to_owned(),
                last_name: None,
                username: Some("@MyBot".to_owned()),
                language_code: None,
                is_premium: false,
                added_to_attachment_menu: false,
            },
            active_usernames: Some(vec!["MyBot".to_owned()]),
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
        };

        assert_eq!(me.all_usernames().collect::<Vec<_>>(), vec!["MyBot"]);
        assert_eq!(me.bot_invite_url(), Some("https://t.me/botinvite/MyBot".parse().unwrap()));

        me.user.username = Some("@".to_owned());
        me.active_usernames = Some(vec!["AltBot".to_owned()]);
        assert_eq!(me.all_usernames().collect::<Vec<_>>(), vec!["AltBot"]);
        assert_eq!(me.bot_invite_url(), Some("https://t.me/botinvite/AltBot".parse().unwrap()));

        me.active_usernames = None;
        assert!(me.all_usernames().next().is_none());
        assert_eq!(me.bot_invite_url(), None);
    }

    #[test]
    fn deser_has_topics_enabled_and_legacy_fallback() {
        let legacy_json = r#"{
            "id": 42,
            "is_bot": true,
            "first_name": "First",
            "username": "SomethingSomethingBot",
            "can_join_groups": false,
            "can_read_all_group_messages": false,
            "supports_inline_queries": false,
            "has_main_web_app": false
        }"#;
        let legacy: Me = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(legacy.active_usernames, None);
        assert_eq!(legacy.inline_query_placeholder, None);
        assert!(!legacy.needs_inline_query_location);
        assert!(!legacy.has_topic_sidebar);
        assert!(!legacy.has_topics_enabled);
        assert!(!legacy.allows_users_to_create_topics);
        assert!(!legacy.can_manage_bots);
        assert!(!legacy.supports_guest_queries);
        assert!(!legacy.supports_join_request_queries);

        let modern_json = r#"{
            "id": 42,
            "is_bot": true,
            "first_name": "First",
            "username": "SomethingSomethingBot",
            "active_usernames": ["SomethingSomethingBot", "FragBot"],
            "can_join_groups": false,
            "can_read_all_group_messages": false,
            "supports_inline_queries": true,
            "inline_query_placeholder": "Search...",
            "needs_inline_query_location": true,
            "can_connect_to_business": true,
            "has_main_web_app": false,
            "has_topics_enabled": true,
            "allows_users_to_create_topics": true,
            "has_topic_sidebar": true,
            "can_manage_bots": true,
            "supports_guest_queries": true,
            "supports_join_request_queries": true
        }"#;
        let modern: BotFullInfo = serde_json::from_str(modern_json).unwrap();
        assert_eq!(
            modern.active_usernames.as_deref(),
            Some(&["SomethingSomethingBot".to_owned(), "FragBot".to_owned()][..])
        );
        assert_eq!(modern.inline_query_placeholder.as_deref(), Some("Search..."));
        assert!(modern.needs_inline_query_location);
        assert!(modern.has_topic_sidebar);
        assert!(modern.has_topics_enabled);
        assert!(modern.allows_users_to_create_topics);
        assert!(modern.can_manage_bots);
        assert!(modern.supports_guest_queries);
        assert!(modern.supports_join_request_queries);
        let roundtrip: Me = serde_json::from_str(&serde_json::to_string(&modern).unwrap()).unwrap();
        assert_eq!(modern, roundtrip);
    }
}
