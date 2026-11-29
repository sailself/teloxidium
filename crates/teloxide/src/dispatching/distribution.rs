use teloxide_core::types::{ChatId, Update, UpdateKind};

/// Default distribution key for dispatching.
#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct DefaultKey(ChatId);

pub(crate) fn default_distribution_function(update: &Update) -> Option<DefaultKey> {
    // Generation-stop callbacks must run concurrently so they aren't queued
    // behind the active streaming handler for the same chat.
    if matches!(update.kind, UpdateKind::StoppedMessageGeneration(_)) {
        return None;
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
}
