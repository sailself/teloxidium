use std::ops::Deref;

use serde::{Deserialize, Serialize};

use crate::types::User;

/// Returned only in [`GetMe`].
///
/// [`GetMe`]: crate::payloads::GetMe
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Me {
    #[serde(flatten)]
    pub user: User,

    /// `true`, if the bot can be invited to groups.
    pub can_join_groups: bool,

    /// `true`, if [privacy mode] is disabled for the bot.
    ///
    /// [privacy mode]: https://core.telegram.org/bots#privacy-mode
    pub can_read_all_group_messages: bool,

    /// `true`, if the bot supports inline queries.
    pub supports_inline_queries: bool,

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

    /// `true`, if the bot can be used to manage other bots.
    #[serde(default)]
    pub can_manage_bots: bool,

    /// `true`, if the bot supports guest-mode queries.
    #[serde(default)]
    pub supports_guest_queries: bool,

    /// `true`, if the bot can act as a guard bot processing chat join request
    /// queries.
    #[serde(default)]
    pub supports_join_request_queries: bool,
}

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
}

impl Deref for Me {
    type Target = User;

    fn deref(&self) -> &Self::Target {
        &self.user
    }
}

#[cfg(test)]
mod tests {
    use crate::types::{Me, User, UserId};

    #[test]
    fn convenience_methods_work() {
        let me = Me {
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
            can_join_groups: false,
            can_read_all_group_messages: false,
            supports_inline_queries: false,
            can_connect_to_business: false,
            has_main_web_app: false,
            has_topics_enabled: false,
            allows_users_to_create_topics: false,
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

        let mut without_username = me;
        without_username.user.username = None;
        assert_eq!(without_username.try_username(), None);
        assert_eq!(without_username.try_mention(), None);
        assert_eq!(without_username.try_tme_url(), None);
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
            "can_join_groups": false,
            "can_read_all_group_messages": false,
            "supports_inline_queries": false,
            "can_connect_to_business": true,
            "has_main_web_app": false,
            "has_topics_enabled": true,
            "allows_users_to_create_topics": true,
            "can_manage_bots": true,
            "supports_guest_queries": true,
            "supports_join_request_queries": true
        }"#;
        let modern: Me = serde_json::from_str(modern_json).unwrap();
        assert!(modern.has_topics_enabled);
        assert!(modern.allows_users_to_create_topics);
        assert!(modern.can_manage_bots);
        assert!(modern.supports_guest_queries);
        assert!(modern.supports_join_request_queries);
        let roundtrip: Me = serde_json::from_str(&serde_json::to_string(&modern).unwrap()).unwrap();
        assert_eq!(modern, roundtrip);
    }
}
