use serde::{Deserialize, Serialize};

/// This object represents a bot command.
///
/// [The official docs](https://core.telegram.org/bots/api#botcommand).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct BotCommand {
    /// Text of the command, 1-32 characters.
    ///
    /// Can contain only lowercase English letters, digits and underscores.
    pub command: String,

    /// Description of the command, 3-256 characters.
    pub description: String,

    /// `true`, if the command sends an ephemeral message, which can be seen
    /// only by the sender of the message and the bot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_ephemeral: bool,
}

impl BotCommand {
    pub fn new<S1, S2>(command: S1, description: S2) -> Self
    where
        S1: Into<String>,
        S2: Into<String>,
    {
        Self { command: command.into(), description: description.into(), is_ephemeral: false }
    }

    pub fn command<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.command = val.into();
        self
    }

    pub fn description<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.description = val.into();
        self
    }

    /// Sets [`is_ephemeral`](Self::is_ephemeral).
    #[must_use]
    pub const fn is_ephemeral(mut self, val: bool) -> Self {
        self.is_ephemeral = val;
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, json, to_value};

    use super::*;

    #[test]
    fn bot_command_is_ephemeral_and_legacy_fallback() {
        let legacy: BotCommand =
            from_str(r#"{"command":"help","description":"Show help"}"#).unwrap();
        assert!(!legacy.is_ephemeral);
        assert_eq!(
            to_value(&legacy).unwrap(),
            json!({"command": "help", "description": "Show help"})
        );

        let ephemeral = BotCommand::new("secret", "Secret reply").is_ephemeral(true);
        let serialized = to_value(&ephemeral).unwrap();
        assert_eq!(
            serialized,
            json!({"command": "secret", "description": "Secret reply", "is_ephemeral": true})
        );
        assert_eq!(serde_json::from_value::<BotCommand>(serialized).unwrap(), ephemeral);
    }
}
