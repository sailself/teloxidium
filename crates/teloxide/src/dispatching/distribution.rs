use teloxide_core::types::{ChatId, Update, UpdateKind};

/// Default distribution key for dispatching.
#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct DefaultKey(ChatId);

pub(crate) fn default_distribution_function(update: &Update) -> Option<DefaultKey> {
    // Bypass per-chat serialization for:
    // - `StoppedMessageGeneration`: must run concurrently so it isn't queued behind
    //   the active streaming handler for the same chat.
    // - `ChatJoinRequest` with `query_id`: guard-bot join-request queries have a
    //   10-second SLA and must not stall behind unrelated chat traffic.
    // - `GuestMessage`: isolated from regular chat state (matching `GetChatId`) so
    //   guest messages don't serialize behind unrelated chats sharing an ID.
    match &update.kind {
        UpdateKind::StoppedMessageGeneration(_) | UpdateKind::GuestMessage(_) => return None,
        UpdateKind::ChatJoinRequest(req) if req.query_id.is_some() => return None,
        _ => {}
    }
    update.chat().map(|c| c.id).map(DefaultKey)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopped_message_generation_bypasses_per_chat_queue() {
        let msg_update: Update = serde_json::from_str(
            r#"{
                "update_id": 1,
                "message": {
                    "message_id": 10,
                    "chat": { "id": 42, "first_name": "Ada", "type": "private" },
                    "date": 1787500000,
                    "text": "prompt"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(default_distribution_function(&msg_update), Some(DefaultKey(ChatId(42))));

        let stop_update: Update = serde_json::from_str(
            r#"{
                "update_id": 2,
                "stopped_message_generation": {
                    "chat": { "id": 42, "first_name": "Ada", "type": "private" },
                    "draft_id": 7
                }
            }"#,
        )
        .unwrap();
        assert_eq!(default_distribution_function(&stop_update), None);
    }

    #[test]
    fn chat_join_request_query_and_guest_message_bypass_per_chat_queue() {
        let guarded_join_request: Update = serde_json::from_str(
            r#"{
                "update_id": 3,
                "chat_join_request": {
                    "chat": { "id": -1001, "title": "Guarded", "type": "supergroup" },
                    "from": { "id": 42, "is_bot": false, "first_name": "Applicant" },
                    "user_chat_id": 42,
                    "date": 1781136000,
                    "query_id": "jrq-99"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(default_distribution_function(&guarded_join_request), None);

        let regular_join_request: Update = serde_json::from_str(
            r#"{
                "update_id": 4,
                "chat_join_request": {
                    "chat": { "id": -1001, "title": "Regular", "type": "supergroup" },
                    "from": { "id": 43, "is_bot": false, "first_name": "Applicant" },
                    "user_chat_id": 43,
                    "date": 1781136000
                }
            }"#,
        )
        .unwrap();
        assert_eq!(
            default_distribution_function(&regular_join_request),
            Some(DefaultKey(ChatId(-1001)))
        );

        let guest_update: Update = serde_json::from_str(
            r#"{
                "update_id": 5,
                "guest_message": {
                    "message_id": 11,
                    "chat": { "id": 42, "first_name": "Ada", "type": "private" },
                    "date": 1787500000,
                    "text": "hello from guest"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(default_distribution_function(&guest_update), None);
    }
}
