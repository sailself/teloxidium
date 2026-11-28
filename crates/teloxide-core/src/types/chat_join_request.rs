use chrono::{DateTime, Utc};
use derive_more::derive::From;
use serde::{Deserialize, Serialize};

use crate::types::{Chat, ChatId, ChatInviteLink, User};

/// Unique identifier of a chat join request query.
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
pub struct ChatJoinRequestQueryId(pub String);

/// Result of processing a chat join request query via
/// [`AnswerChatJoinRequestQuery`].
///
/// [`AnswerChatJoinRequestQuery`]: crate::payloads::AnswerChatJoinRequestQuery
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ChatJoinRequestQueryResult {
    /// Allow the user to join the chat.
    Approve,
    /// Disallow the user to join the chat.
    Decline,
    /// Leave the decision to other administrators.
    Queue,
}

/// Represents a join request sent to a chat.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatJoinRequest {
    /// Chat to which the request was sent
    pub chat: Chat,
    /// User that sent the join request
    pub from: User,
    /// Identifier of a private chat with the user who sent the join request.
    /// The bot can use this identifier for 5 minutes to send messages until
    /// the join request is processed, assuming no other administrator
    /// contacted the user.
    pub user_chat_id: ChatId,
    /// Date the request was sent in Unix time
    #[serde(with = "crate::types::serde_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "i64"))]
    pub date: DateTime<Utc>,
    /// Bio of the user.
    pub bio: Option<String>,
    /// Chat invite link that was used by the user to send the join request
    pub invite_link: Option<ChatInviteLink>,
    /// Identifier of the join request query; for bots assigned to process join
    /// requests only. If present, the bot must call
    /// [`SendChatJoinRequestWebApp`] or directly call
    /// [`AnswerChatJoinRequestQuery`] within 10 seconds.
    ///
    /// [`SendChatJoinRequestWebApp`]: crate::payloads::SendChatJoinRequestWebApp
    /// [`AnswerChatJoinRequestQuery`]: crate::payloads::AnswerChatJoinRequestQuery
    pub query_id: Option<ChatJoinRequestQueryId>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Update, UpdateKind};

    #[test]
    fn bot_api_10_1_join_request_query_roundtrip_and_legacy_fallback() {
        let update_json = r#"{
            "update_id": 501,
            "chat_join_request": {
                "chat": { "id": -1001, "title": "Guarded", "type": "supergroup" },
                "from": { "id": 42, "is_bot": false, "first_name": "Applicant" },
                "user_chat_id": 42,
                "date": 1781136000,
                "query_id": "jrq-99"
            }
        }"#;
        let update: Update = serde_json::from_str(update_json).unwrap();
        match &update.kind {
            UpdateKind::ChatJoinRequest(req) => {
                assert_eq!(req.query_id, Some(ChatJoinRequestQueryId("jrq-99".to_owned())));
            }
            other => panic!("expected ChatJoinRequest, got {other:?}"),
        }

        let legacy_json = r#"{
            "chat": { "id": -1001, "title": "Legacy", "type": "supergroup" },
            "from": { "id": 43, "is_bot": false, "first_name": "Old" },
            "user_chat_id": 43,
            "date": 1781136000
        }"#;
        let legacy: ChatJoinRequest = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(legacy.query_id, None);

        assert_eq!(
            serde_json::to_string(&ChatJoinRequestQueryResult::Approve).unwrap(),
            r#""approve""#
        );
        assert_eq!(
            serde_json::to_string(&ChatJoinRequestQueryResult::Decline).unwrap(),
            r#""decline""#
        );
        assert_eq!(
            serde_json::to_string(&ChatJoinRequestQueryResult::Queue).unwrap(),
            r#""queue""#
        );
    }
}
