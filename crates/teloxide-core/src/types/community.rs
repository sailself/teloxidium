use serde::{Deserialize, Serialize};

/// Unique identifier for a [`Community`].
#[derive(
    Default,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    derive_more::Display,
    Serialize,
    Deserialize
)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct CommunityId(pub i64);

/// Represents a community (a group of chats).
///
/// [The official docs](https://core.telegram.org/bots/api#community).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Community {
    /// Unique identifier for this community.
    pub id: CommunityId,

    /// Name of the community.
    pub name: String,
}

/// Describes a service message about a chat or a bot being added to a
/// community.
///
/// [The official docs](https://core.telegram.org/bots/api#communitychatadded).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct CommunityChatAdded {
    /// The new community to which the chat or the bot belongs.
    pub community: Community,
}

/// Describes a service message about a chat being joined by a user from a
/// community.
///
/// [The official docs](https://core.telegram.org/bots/api#communitychatjoined).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct CommunityChatJoined {
    /// The community from which the chat was joined.
    pub community: Community,
}

/// Describes a service message about a chat or a bot being removed from a
/// community. Currently holds no information.
///
/// [The official docs](https://core.telegram.org/bots/api#communitychatremoved).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct CommunityChatRemoved {}

#[cfg(test)]
mod tests {
    use serde_json::{from_value, json, to_value};

    use super::*;

    #[test]
    fn community_types_roundtrip() {
        let added = CommunityChatAdded {
            community: Community { id: CommunityId(9_007_199_254_740_991), name: "Rust".into() },
        };
        let added_json = to_value(&added).unwrap();
        assert_eq!(
            added_json,
            json!({"community": {"id": 9_007_199_254_740_991_i64, "name": "Rust"}})
        );
        assert_eq!(from_value::<CommunityChatAdded>(added_json).unwrap(), added);

        let removed: CommunityChatRemoved = from_value(json!({})).unwrap();
        assert_eq!(removed, CommunityChatRemoved {});
        assert_eq!(to_value(removed).unwrap(), json!({}));
    }
}
