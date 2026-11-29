use serde::{Deserialize, Serialize};

use crate::types::User;

/// This object represents a service message about a user allowing a bot to
/// write messages after adding the bot to the attachment menu, launching a Web
/// App from a link, accepting an explicit request from a Web App sent by the
/// method `requestWriteAccess`, or being invited to the private chat with the
/// bot by the owner of the bot.
///
/// [The official docs](https://core.telegram.org/bots/api#writeaccessallowed).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WriteAccessAllowed {
    /// Name of the Web App which was launched from a link
    pub web_app_name: Option<String>,
    /// `true`, if the access was granted after the user accepted an explicit
    /// request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    pub from_request: Option<bool>,
    /// `true`, if the access was granted when the bot was added to the
    /// attachment or side menu
    pub from_attachment_menu: Option<bool>,
    /// The owner of the bot, if the access was granted when the owner invited
    /// the user to the private chat with the bot. Bot owners can invite up to
    /// 10 users at once by pressing the link
    /// `https://t.me/botinvite/<bot_username>`.
    pub inviter: Option<User>,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, to_string};

    use super::*;
    use crate::types::UserId;

    #[test]
    fn write_access_allowed_roundtrip_and_legacy_fallback() {
        let legacy: WriteAccessAllowed = from_str(r#"{"from_attachment_menu":true}"#).unwrap();
        assert_eq!(legacy.inviter, None);
        assert_eq!(legacy.from_attachment_menu, Some(true));

        let with_inviter_json = r#"{
            "inviter": {
                "id": 77,
                "is_bot": false,
                "first_name": "Owner",
                "username": "owner"
            }
        }"#;
        let with_inviter: WriteAccessAllowed = from_str(with_inviter_json).unwrap();
        assert_eq!(with_inviter.inviter.as_ref().map(|u| u.id), Some(UserId(77)));
        assert_eq!(
            from_str::<WriteAccessAllowed>(&to_string(&with_inviter).unwrap()).unwrap(),
            with_inviter
        );
    }
}
