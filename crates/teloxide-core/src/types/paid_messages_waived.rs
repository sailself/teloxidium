use serde::{Deserialize, Serialize};

/// Describes a service message about the sender of the message using a link of
/// the other user, which allows sending messages to the user without paying
/// Telegram Stars. Currently holds no information.
///
/// [The official docs](https://core.telegram.org/bots/api#paidmessageswaived).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct PaidMessagesWaived {}
