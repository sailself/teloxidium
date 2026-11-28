use reqwest::Url;
use serde::{Deserialize, Serialize};

/// Represents an HTTP link.
///
/// [The official docs](https://core.telegram.org/bots/api#link).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Link {
    /// URL of the link.
    pub url: Url,
}

impl Link {
    /// Creates a new [`Link`].
    #[must_use]
    pub const fn new(url: Url) -> Self {
        Self { url }
    }

    /// Sets the URL of the link.
    #[must_use]
    pub fn url(mut self, val: Url) -> Self {
        self.url = val;
        self
    }
}
