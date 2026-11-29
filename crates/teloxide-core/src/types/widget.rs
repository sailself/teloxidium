use derive_more::derive::From;
use serde::{Deserialize, Serialize};

use crate::types::{Chat, ChatType, MessageId, TonWalletCard, User};

/// Unique identifier of a shared widget.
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
pub struct WidgetId(pub String);

/// Unique identifier for an incoming widget query.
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
pub struct WidgetQueryId(pub String);

/// Describes an HTML widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widget).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Widget {
    /// Unique identifier of the shared widget, which can be used to send the
    /// widget again using
    /// [`SendSharedWidget`](crate::payloads::SendSharedWidget);
    /// `None` if the widget isn't shared.
    pub id: Option<WidgetId>,

    /// Width of the widget in logical pixels; `None` if the widget must occupy
    /// the whole width of the message bubble.
    pub width: Option<u32>,

    /// Height of the widget in logical pixels; `None` if the height of the
    /// widget isn't fixed.
    pub height: Option<u32>,

    /// HTML code of the widget.
    pub html: String,

    /// Public data of the widget, which is available wherever the widget is
    /// shown. All messages with a shared widget have the same public data.
    pub public_data: Option<String>,

    /// Data of the widget, which is specific to the message.
    pub chat_data: Option<String>,
}

/// Describes a TON wallet of the user, which is used in a query from a widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerywallet).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryWallet {
    /// Address of the wallet.
    pub address: String,

    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a
    /// decimal number.
    pub amount: String,

    /// Hex-encoded public key of the wallet; `None` if unknown.
    pub public_key: Option<String>,

    /// Base64-encoded serialized `StateInit` of the wallet contract; `None` if
    /// and only if `public_key` is `None`.
    pub state_init: Option<String>,
}

/// Describes the type of a query from a widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytype).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetQueryType {
    /// The query contains data for the bot.
    Data(WidgetQueryTypeData),
    /// The query contains data signed by a TON wallet of the user.
    SignData(WidgetQueryTypeSignData),
    /// The query notifies the bot about a transaction sent from a TON wallet of
    /// the user.
    SentTransaction(WidgetQueryTypeSentTransaction),
}

/// The widget query contains data for the bot.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypedata).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeData {
    /// TON wallet card of the user who sent the query, if it was sent to the
    /// bot along with the query.
    pub wallet_card: Option<TonWalletCard>,
}

/// The widget query contains data signed by a TON wallet of the user who sent
/// the query. The data is signed for the domain `bot<bot_id>`, where `<bot_id>`
/// is the identifier of the bot.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypesigndata).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSignData {
    /// The wallet that signed the data.
    pub wallet: WidgetQueryWallet,

    /// JSON-serialized signed data.
    pub sign_data: String,
}

/// The widget query notifies the bot about a transaction sent from a TON wallet
/// of the user who sent the query.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypesenttransaction).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSentTransaction {
    /// The wallet from which the transaction was sent.
    pub wallet: WidgetQueryWallet,

    /// Value of `msg_hash` of the transaction.
    pub msg_hash: String,
}

/// Represents an incoming query from a widget in a message sent by the bot or
/// via the bot. Use [`AnswerWidgetQuery`] to answer the query.
///
/// [`AnswerWidgetQuery`]: crate::payloads::AnswerWidgetQuery
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquery).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQuery {
    /// Unique identifier for this query.
    pub id: WidgetQueryId,

    /// Sender.
    pub from: User,

    /// Chat with the message containing the widget; `None` if the widget is in
    /// an inline message.
    pub chat: Option<Chat>,

    /// Identifier of the message containing the widget; `None` if the widget is
    /// in an inline message.
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,

    /// Identifier of the inline message containing the widget.
    pub inline_message_id: Option<String>,

    /// Global identifier, uniquely corresponding to the chat to which the
    /// message with the widget was sent.
    pub chat_instance: String,

    /// For widgets in inline messages, type of the chat to which the message
    /// was sent.
    pub chat_type: Option<ChatType>,

    /// Type of the query.
    pub r#type: WidgetQueryType,

    /// Data of the query, 1-64 bytes.
    pub data: String,

    /// Unique identifier of the shared widget, which sent the query; `None` if
    /// the widget isn't shared.
    pub widget_id: Option<WidgetId>,
}

/// Represents an incoming query from a forwarded message with a shared widget
/// created by the bot. Use [`AnswerWidgetQuery`] to answer the query.
///
/// [`AnswerWidgetQuery`]: crate::payloads::AnswerWidgetQuery
///
/// [The official docs](https://core.telegram.org/bots/api#sharedwidgetquery).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query.
    pub id: WidgetQueryId,

    /// Sender.
    pub from: User,

    /// Type of the query.
    pub r#type: WidgetQueryType,

    /// Data of the query, 1-64 bytes.
    pub data: String,

    /// Unique identifier of the shared widget, which sent the query.
    pub widget_id: WidgetId,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, to_string};

    use super::*;

    #[test]
    fn widget_and_queries_roundtrip() {
        let widget_json = r#"{
            "id": "w-shared-1",
            "width": 320,
            "height": 200,
            "html": "<div>Hello</div>",
            "public_data": "{\"v\":1}",
            "chat_data": "{\"n\":2}"
        }"#;
        let widget: Widget = from_str(widget_json).unwrap();
        assert_eq!(widget.id, Some(WidgetId("w-shared-1".into())));
        assert_eq!(widget.width, Some(320));
        assert_eq!(widget.height, Some(200));
        assert_eq!(from_str::<Widget>(&to_string(&widget).unwrap()).unwrap(), widget);

        let min_widget: Widget = from_str(r#"{"html":"<b>Min</b>"}"#).unwrap();
        assert_eq!(min_widget.id, None);
        assert_eq!(min_widget.width, None);
        assert_eq!(min_widget.public_data, None);

        let inline_query_json = r#"{
            "id": "wq-1",
            "from": { "id": 7, "is_bot": false, "first_name": "Ada" },
            "inline_message_id": "inl-99",
            "chat_instance": "ci-1",
            "chat_type": "private",
            "type": { "type": "data" },
            "data": "clicked",
            "widget_id": "w-shared-1"
        }"#;
        let inline_query: WidgetQuery = from_str(inline_query_json).unwrap();
        assert_eq!(inline_query.chat, None);
        assert_eq!(inline_query.message_id, None);
        assert_eq!(inline_query.chat_type, Some(ChatType::Private));
        assert!(matches!(
            inline_query.r#type,
            WidgetQueryType::Data(WidgetQueryTypeData { wallet_card: None })
        ));
        assert_eq!(
            from_str::<WidgetQuery>(&to_string(&inline_query).unwrap()).unwrap(),
            inline_query
        );

        let sign_query_json = r#"{
            "id": "wq-2",
            "from": { "id": 7, "is_bot": false, "first_name": "Ada" },
            "chat": { "id": 100, "first_name": "Ada", "type": "private" },
            "message_id": 55,
            "chat_instance": "ci-2",
            "type": {
                "type": "sign_data",
                "wallet": {
                    "address": "EQD...",
                    "amount": "1000000000",
                    "public_key": "abcd",
                    "state_init": "base64state"
                },
                "sign_data": "{\"sig\":\"ok\"}"
            },
            "data": "sign"
        }"#;
        let sign_query: WidgetQuery = from_str(sign_query_json).unwrap();
        assert_eq!(sign_query.message_id, Some(MessageId(55)));
        assert!(matches!(sign_query.r#type, WidgetQueryType::SignData(_)));
        assert_eq!(from_str::<WidgetQuery>(&to_string(&sign_query).unwrap()).unwrap(), sign_query);

        let shared_tx_json = r#"{
            "id": "wq-3",
            "from": { "id": 8, "is_bot": false, "first_name": "Bob" },
            "type": {
                "type": "sent_transaction",
                "wallet": { "address": "UQD...", "amount": "500" },
                "msg_hash": "hash-xyz"
            },
            "data": "tx",
            "widget_id": "w-shared-2"
        }"#;
        let shared_tx: SharedWidgetQuery = from_str(shared_tx_json).unwrap();
        assert_eq!(shared_tx.widget_id, WidgetId("w-shared-2".into()));
        assert!(matches!(shared_tx.r#type, WidgetQueryType::SentTransaction(_)));
        assert_eq!(
            from_str::<SharedWidgetQuery>(&to_string(&shared_tx).unwrap()).unwrap(),
            shared_tx
        );
    }
}
