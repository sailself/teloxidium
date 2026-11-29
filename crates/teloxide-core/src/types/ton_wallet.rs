use serde::{Deserialize, Serialize};

use crate::types::{AreaPosition, UniqueGift};

/// Represents an attribute of an NFT in the TON blockchain.
///
/// [The official docs](https://core.telegram.org/bots/api#tonnftattribute).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonNftAttribute {
    /// Trait type of the attribute.
    pub trait_type: String,

    /// Value of the attribute.
    pub value: String,
}

/// Represents an NFT in the TON blockchain.
///
/// [The official docs](https://core.telegram.org/bots/api#tonnft).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonNft {
    /// Address of the NFT.
    pub address: String,

    /// Address of the collection to which the NFT belongs; `None` if unknown.
    pub collection_address: Option<String>,

    /// Index of the NFT among all NFTs from the collection as a decimal number.
    pub index: String,

    /// Name of the NFT.
    pub name: String,

    /// Description of the NFT.
    pub description: String,

    /// Attributes of the NFT.
    pub attributes: Option<Vec<TonNftAttribute>>,

    /// The unique gift corresponding to the NFT.
    pub gift: Option<Box<UniqueGift>>,
}

/// Describes a sticker on a TON wallet card.
///
/// [The official docs](https://core.telegram.org/bots/api#tonwalletcardsticker).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletCardSticker {
    /// Position of the sticker on the card.
    pub position: AreaPosition,

    /// The NFT shown as the sticker.
    pub nft: TonNft,
}

/// Describes a TON wallet card, which is shown on the profile page of a user to
/// everyone.
///
/// [The official docs](https://core.telegram.org/bots/api#tonwalletcard).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletCard {
    /// Address of the wallet.
    pub address: String,

    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a
    /// decimal number.
    pub amount: String,

    /// Stickers placed on the card.
    pub stickers: Vec<TonWalletCardSticker>,

    /// Address of the NFT of one of the stickers, whose colors must be used
    /// for the card background; `None` if the default background must be used.
    pub background_nft_address: Option<String>,
}

/// Describes a service message about a transfer with a TON wallet.
///
/// [The official docs](https://core.telegram.org/bots/api#tonwallettransfer).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction; may be empty if the transfer
    /// hasn't been sent yet.
    pub transaction_id: String,

    /// Address of the transfer peer in the TON blockchain.
    pub peer_address: String,

    /// The amount of transferred cryptocurrency, in the smallest units of the
    /// cryptocurrency, as a decimal number; negative for outgoing transfers.
    pub amount: String,

    /// Comment added to the transfer; `None` if the comment is encrypted.
    pub comment: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::{from_str, to_string};

    use super::*;

    #[test]
    fn ton_wallet_card_and_transfer_roundtrip() {
        let card_json = r#"{
            "address": "UQD_WALLET",
            "amount": "2500000000",
            "stickers": [{
                "position": {
                    "x_percentage": 25.0,
                    "y_percentage": 50.0,
                    "width_percentage": 15.0,
                    "height_percentage": 15.0,
                    "rotation_angle": 12.5,
                    "corner_radius_percentage": 2.0
                },
                "nft": {
                    "address": "EQD_NFT",
                    "collection_address": "EQD_COLL",
                    "index": "42",
                    "name": "Plush Pepe #42",
                    "description": "Collectible",
                    "attributes": [{ "trait_type": "Backdrop", "value": "Sapphire" }]
                }
            }],
            "background_nft_address": "EQD_NFT"
        }"#;
        let card: TonWalletCard = from_str(card_json).unwrap();
        assert_eq!(card.stickers.len(), 1);
        assert_eq!(card.stickers[0].position.x_percentage, 25.0);
        assert_eq!(card.stickers[0].nft.attributes.as_ref().unwrap()[0].trait_type, "Backdrop");
        assert_eq!(from_str::<TonWalletCard>(&to_string(&card).unwrap()).unwrap(), card);

        let transfer_json = r#"{
            "transaction_id": "tx-1",
            "peer_address": "UQD_PEER",
            "amount": "-100000000",
            "comment": "tip"
        }"#;
        let transfer: TonWalletTransfer = from_str(transfer_json).unwrap();
        assert_eq!(transfer.comment.as_deref(), Some("tip"));
        assert_eq!(
            from_str::<TonWalletTransfer>(&to_string(&transfer).unwrap()).unwrap(),
            transfer
        );

        let encrypted: TonWalletTransfer =
            from_str(r#"{"transaction_id":"","peer_address":"UQD_PEER","amount":"500000000"}"#)
                .unwrap();
        assert_eq!(encrypted.comment, None);
    }
}
