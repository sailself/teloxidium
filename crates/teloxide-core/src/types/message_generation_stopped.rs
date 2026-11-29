use serde::{Deserialize, Serialize};

use crate::types::{Chat, DraftId, ThreadId};

/// Describes an update about a user stopping message generation.
///
/// [The official docs](https://core.telegram.org/bots/api#messagegenerationstopped).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct MessageGenerationStopped {
    /// Chat in which the message was generated.
    pub chat: Chat,

    /// Unique identifier of the message thread in which the message was
    /// generated.
    pub message_thread_id: Option<ThreadId>,

    /// Unique identifier of the message draft which was stopped.
    pub draft_id: DraftId,
}
