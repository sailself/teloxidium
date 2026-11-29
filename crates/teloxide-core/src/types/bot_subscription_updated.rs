use serde::{Deserialize, Serialize};

use crate::types::User;

/// The new state of a user payment subscription toward a bot.
///
/// [The official docs](https://core.telegram.org/bots/api#botsubscriptionupdated).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum BotSubscriptionState {
    /// The user canceled the subscription.
    Canceled,
    /// The user re-enabled a previously canceled subscription.
    Active,
    /// Payment for the subscription failed.
    Failed,
    /// Forward-compatibility fallback for future Bot API subscription states.
    #[cfg_attr(test, schemars(skip))]
    #[serde(other)]
    Unknown,
}

/// Contains information about changes to a user payment subscription toward the
/// current bot.
///
/// [The official docs](https://core.telegram.org/bots/api#botsubscriptionupdated).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct BotSubscriptionUpdated {
    /// User who subscribed for payments toward the bot.
    pub user: User,

    /// Bot-specified invoice payload.
    pub invoice_payload: String,

    /// The new state of the subscription.
    pub state: BotSubscriptionState,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_value, json, to_value};

    use super::*;

    #[test]
    fn bot_subscription_updated_states_and_forward_compat() {
        for (wire, expected) in [
            ("canceled", BotSubscriptionState::Canceled),
            ("active", BotSubscriptionState::Active),
            ("failed", BotSubscriptionState::Failed),
            ("paused_future", BotSubscriptionState::Unknown),
        ] {
            let payload = json!({
                "user": { "id": 77, "is_bot": false, "first_name": "Ada" },
                "invoice_payload": "pro-plan",
                "state": wire
            });
            let parsed: BotSubscriptionUpdated = from_value(payload.clone()).unwrap();
            assert_eq!(parsed.state, expected);
            assert_eq!(parsed.invoice_payload, "pro-plan");
            if wire != "paused_future" {
                assert_eq!(to_value(&parsed).unwrap()["state"], wire);
            }
        }
    }
}
