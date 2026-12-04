use serde::{Deserialize, Serialize};

use crate::types::{
    Animation, Audio, Chat, Checklist, Contact, Dice, Document, Game, Giveaway, GiveawayWinners,
    Invoice, LinkPreviewOptions, LivePhoto, Location, MessageId, MessageOrigin, PaidMediaInfo,
    PhotoSize, Poll, Sticker, Story, Venue, Video, VideoNote, Voice, Widget,
};

/// This object contains information about a message that is being replied to,
/// which may come from another chat or forum topic.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message.
    pub origin: MessageOrigin,
    /// Chat the original message belongs to. Available only if the chat is a
    /// supergroup or a channel.
    pub chat: Option<Chat>,
    /// Unique message identifier inside the original chat. Available only if
    /// the original chat is a supergroup or a channel.
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,
    /// Options used for link preview generation for the original message, if it
    /// is a text message.
    pub link_preview_options: Option<LinkPreviewOptions>,
    /// _true_, if the message media is covered by a spoiler animation.
    #[serde(default)]
    pub has_media_spoiler: bool,

    /// Content that Telegram includes about the original message, if any.
    #[serde(flatten)]
    pub kind: Option<ExternalReplyInfoKind>,
}

#[derive(Clone, Copy)]
enum ContentKind {
    Animation,
    Audio,
    Contact,
    Dice,
    PaidMedia,
    Game,
    Venue,
    Location,
    LivePhoto,
    Photo,
    Document,
    Poll,
    Checklist,
    Sticker,
    Story,
    Giveaway,
    GiveawayWinners,
    Video,
    VideoNote,
    Voice,
    Widget,
    Invoice,
}

impl ContentKind {
    const fn rank(self) -> u8 {
        match self {
            Self::Animation => 0,
            Self::Audio => 1,
            Self::Contact => 2,
            Self::Dice => 3,
            Self::PaidMedia => 4,
            Self::Game => 5,
            Self::Venue => 6,
            Self::Location => 7,
            Self::LivePhoto => 8,
            Self::Photo => 9,
            Self::Document => 10,
            Self::Poll => 11,
            Self::Checklist => 12,
            Self::Sticker => 13,
            Self::Story => 14,
            Self::Giveaway => 15,
            Self::GiveawayWinners => 16,
            Self::Video => 17,
            Self::VideoNote => 18,
            Self::Voice => 19,
            Self::Widget => 20,
            Self::Invoice => 21,
        }
    }

    fn decode(
        self,
        val: serde_json::Value,
        fallback_photo: Option<serde_json::Value>,
    ) -> Result<ExternalReplyInfoKind, serde_json::Error> {
        match self {
            Self::Animation => Animation::deserialize(val).map(ExternalReplyInfoKind::Animation),
            Self::Audio => Audio::deserialize(val).map(ExternalReplyInfoKind::Audio),
            Self::Contact => Contact::deserialize(val).map(ExternalReplyInfoKind::Contact),
            Self::Dice => Dice::deserialize(val).map(ExternalReplyInfoKind::Dice),
            Self::PaidMedia => {
                PaidMediaInfo::deserialize(val).map(ExternalReplyInfoKind::PaidMedia)
            }
            Self::Game => Game::deserialize(val).map(ExternalReplyInfoKind::Game),
            Self::Venue => Venue::deserialize(val).map(ExternalReplyInfoKind::Venue),
            Self::Location => Location::deserialize(val).map(ExternalReplyInfoKind::Location),
            Self::LivePhoto => {
                let mut lp = LivePhoto::deserialize(val)?;
                if lp.photo.is_none() {
                    if let Some(photo_val) = fallback_photo {
                        if let Ok(photo) = Vec::<PhotoSize>::deserialize(photo_val) {
                            lp.photo = Some(photo);
                        }
                    }
                }
                Ok(ExternalReplyInfoKind::LivePhoto(lp))
            }
            Self::Photo => Vec::<PhotoSize>::deserialize(val).map(ExternalReplyInfoKind::Photo),
            Self::Document => Document::deserialize(val).map(ExternalReplyInfoKind::Document),
            Self::Poll => Poll::deserialize(val).map(ExternalReplyInfoKind::Poll),
            Self::Checklist => Checklist::deserialize(val).map(ExternalReplyInfoKind::Checklist),
            Self::Sticker => Sticker::deserialize(val).map(ExternalReplyInfoKind::Sticker),
            Self::Story => Story::deserialize(val).map(ExternalReplyInfoKind::Story),
            Self::Giveaway => Giveaway::deserialize(val).map(ExternalReplyInfoKind::Giveaway),
            Self::GiveawayWinners => {
                GiveawayWinners::deserialize(val).map(ExternalReplyInfoKind::GiveawayWinners)
            }
            Self::Video => Video::deserialize(val).map(ExternalReplyInfoKind::Video),
            Self::VideoNote => VideoNote::deserialize(val).map(ExternalReplyInfoKind::VideoNote),
            Self::Voice => Voice::deserialize(val).map(ExternalReplyInfoKind::Voice),
            Self::Widget => Widget::deserialize(val).map(ExternalReplyInfoKind::Widget),
            Self::Invoice => Invoice::deserialize(val).map(ExternalReplyInfoKind::Invoice),
        }
    }
}

impl<'de> Deserialize<'de> for ExternalReplyInfo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        enum Field {
            Origin,
            Chat,
            MessageId,
            LinkPreviewOptions,
            HasMediaSpoiler,
            Content(ContentKind),
            Ignore,
        }

        impl<'de> Deserialize<'de> for Field {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct FieldVisitor;

                impl serde::de::Visitor<'_> for FieldVisitor {
                    type Value = Field;

                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        formatter.write_str("field identifier")
                    }

                    fn visit_str<E>(self, value: &str) -> Result<Field, E>
                    where
                        E: serde::de::Error,
                    {
                        Ok(match value {
                            "origin" => Field::Origin,
                            "chat" => Field::Chat,
                            "message_id" => Field::MessageId,
                            "link_preview_options" => Field::LinkPreviewOptions,
                            "has_media_spoiler" => Field::HasMediaSpoiler,
                            "animation" => Field::Content(ContentKind::Animation),
                            "audio" => Field::Content(ContentKind::Audio),
                            "contact" => Field::Content(ContentKind::Contact),
                            "dice" => Field::Content(ContentKind::Dice),
                            "paid_media" => Field::Content(ContentKind::PaidMedia),
                            "game" => Field::Content(ContentKind::Game),
                            "venue" => Field::Content(ContentKind::Venue),
                            "location" => Field::Content(ContentKind::Location),
                            "live_photo" => Field::Content(ContentKind::LivePhoto),
                            "photo" => Field::Content(ContentKind::Photo),
                            "document" => Field::Content(ContentKind::Document),
                            "poll" => Field::Content(ContentKind::Poll),
                            "checklist" => Field::Content(ContentKind::Checklist),
                            "sticker" => Field::Content(ContentKind::Sticker),
                            "story" => Field::Content(ContentKind::Story),
                            "giveaway" => Field::Content(ContentKind::Giveaway),
                            "giveaway_winners" => Field::Content(ContentKind::GiveawayWinners),
                            "video" => Field::Content(ContentKind::Video),
                            "video_note" => Field::Content(ContentKind::VideoNote),
                            "voice" => Field::Content(ContentKind::Voice),
                            "widget" => Field::Content(ContentKind::Widget),
                            "invoice" => Field::Content(ContentKind::Invoice),
                            _ => Field::Ignore,
                        })
                    }

                    fn visit_bytes<E>(self, value: &[u8]) -> Result<Field, E>
                    where
                        E: serde::de::Error,
                    {
                        match std::str::from_utf8(value) {
                            Ok(s) => self.visit_str(s),
                            Err(_) => Ok(Field::Ignore),
                        }
                    }
                }

                deserializer.deserialize_identifier(FieldVisitor)
            }
        }

        struct ExternalReplyInfoVisitor;

        impl<'de> serde::de::Visitor<'de> for ExternalReplyInfoVisitor {
            type Value = ExternalReplyInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct ExternalReplyInfo")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut origin: Option<MessageOrigin> = None;
                let mut chat: Option<Chat> = None;
                let mut message_id: Option<MessageId> = None;
                let mut link_preview_options: Option<LinkPreviewOptions> = None;
                let mut has_media_spoiler: Option<bool> = None;
                // Keep only the single highest-precedence non-null content
                // value (plus optional sibling `photo` fallback for `live_photo`).
                // Header fields (`origin`, `chat`, etc.) are decoded directly
                // without intermediate `Value` buffering, while content
                // decoding runs once at the end so any malformed lower-precedence
                // key is ignored regardless of JSON key order.
                let mut best: Option<(ContentKind, serde_json::Value)> = None;
                let mut fallback_photo: Option<serde_json::Value> = None;

                while let Some(field) = map.next_key::<Field>()? {
                    match field {
                        Field::Origin => {
                            if origin.is_some() {
                                return Err(serde::de::Error::duplicate_field("origin"));
                            }
                            origin = Some(map.next_value()?);
                        }
                        Field::Chat => {
                            if chat.is_some() {
                                return Err(serde::de::Error::duplicate_field("chat"));
                            }
                            chat = map.next_value()?;
                        }
                        Field::MessageId => {
                            if message_id.is_some() {
                                return Err(serde::de::Error::duplicate_field("message_id"));
                            }
                            message_id = map.next_value::<Option<i32>>()?.map(MessageId);
                        }
                        Field::LinkPreviewOptions => {
                            if link_preview_options.is_some() {
                                return Err(serde::de::Error::duplicate_field(
                                    "link_preview_options",
                                ));
                            }
                            link_preview_options = map.next_value()?;
                        }
                        Field::HasMediaSpoiler => {
                            if has_media_spoiler.is_some() {
                                return Err(serde::de::Error::duplicate_field("has_media_spoiler"));
                            }
                            has_media_spoiler = Some(map.next_value()?);
                        }
                        Field::Content(ContentKind::Photo) => {
                            if matches!(best, Some((ContentKind::LivePhoto, _))) {
                                if fallback_photo.is_none() {
                                    fallback_photo = map
                                        .next_value::<Option<serde_json::Value>>()?
                                        .filter(|v| !v.is_null());
                                } else {
                                    let _ = map.next_value::<serde::de::IgnoredAny>()?;
                                }
                            } else if best
                                .as_ref()
                                .is_some_and(|(k, _)| k.rank() <= ContentKind::Photo.rank())
                            {
                                let _ = map.next_value::<serde::de::IgnoredAny>()?;
                            } else if let Some(val) = map
                                .next_value::<Option<serde_json::Value>>()?
                                .filter(|v| !v.is_null())
                            {
                                best = Some((ContentKind::Photo, val));
                            }
                        }
                        Field::Content(ContentKind::LivePhoto) => {
                            if best
                                .as_ref()
                                .is_some_and(|(k, _)| k.rank() <= ContentKind::LivePhoto.rank())
                            {
                                let _ = map.next_value::<serde::de::IgnoredAny>()?;
                            } else if let Some(val) = map
                                .next_value::<Option<serde_json::Value>>()?
                                .filter(|v| !v.is_null())
                            {
                                if let Some((ContentKind::Photo, photo_val)) = best.take() {
                                    fallback_photo = Some(photo_val);
                                }
                                best = Some((ContentKind::LivePhoto, val));
                            }
                        }
                        Field::Content(kind) => {
                            if best.as_ref().is_some_and(|(k, _)| k.rank() <= kind.rank()) {
                                let _ = map.next_value::<serde::de::IgnoredAny>()?;
                            } else if let Some(val) = map
                                .next_value::<Option<serde_json::Value>>()?
                                .filter(|v| !v.is_null())
                            {
                                best = Some((kind, val));
                            }
                        }
                        Field::Ignore => {
                            let _ = map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }

                let origin = origin.ok_or_else(|| serde::de::Error::missing_field("origin"))?;
                let kind = match best {
                    None => None,
                    Some((kind, val)) => {
                        Some(kind.decode(val, fallback_photo).map_err(serde::de::Error::custom)?)
                    }
                };

                Ok(ExternalReplyInfo {
                    origin,
                    chat,
                    message_id,
                    link_preview_options,
                    has_media_spoiler: has_media_spoiler.unwrap_or(false),
                    kind,
                })
            }
        }

        deserializer.deserialize_map(ExternalReplyInfoVisitor)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ExternalReplyInfoKind {
    // Note:
    // - `Venue` must be in front of `Location`
    // - `Animation` must be in front of `Document`
    // - `LivePhoto` must be in front of `Photo`
    //
    // This is needed so serde doesn't parse `Venue` as `Location`, `Animation` as `Document`,
    // or `LivePhoto` as `Photo` (for backward compatibility telegram duplicates some fields).
    //
    // See <https://github.com/teloxide/teloxide/issues/481>
    Animation(Animation),
    Audio(Audio),
    Contact(Contact),
    Dice(Dice),
    Document(Document),
    PaidMedia(PaidMediaInfo),
    Game(Game),
    Venue(Venue),
    Location(Location),
    LivePhoto(LivePhoto),
    Photo(Vec<PhotoSize>),
    Poll(Poll),
    Checklist(Checklist),
    Sticker(Sticker),
    Story(Story),
    Giveaway(Giveaway),
    GiveawayWinners(GiveawayWinners),
    Video(Video),
    VideoNote(VideoNote),
    Voice(Voice),
    Widget(Widget),
    Invoice(Invoice),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FileId, FileUniqueId};

    #[test]
    fn live_photo_takes_precedence_over_photo() {
        for json in [
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "has_media_spoiler": true,
                "live_photo": {
                    "photo": [{ "file_id": "p1", "file_unique_id": "pu1", "width": 640, "height": 480 }],
                    "file_id": "lp1",
                    "file_unique_id": "lpu1",
                    "width": 640,
                    "height": 480,
                    "duration": 2
                },
                "photo": [{ "file_id": "p1", "file_unique_id": "pu1", "width": 640, "height": 480 }]
            }"#,
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "has_media_spoiler": true,
                "photo": [{ "file_id": "p1", "file_unique_id": "pu1", "width": 640, "height": 480 }],
                "live_photo": {
                    "photo": [{ "file_id": "p1", "file_unique_id": "pu1", "width": 640, "height": 480 }],
                    "file_id": "lp1",
                    "file_unique_id": "lpu1",
                    "width": 640,
                    "height": 480,
                    "duration": 2
                }
            }"#,
        ] {
            let info: ExternalReplyInfo = serde_json::from_str(json).unwrap();
            match info.kind {
                Some(ExternalReplyInfoKind::LivePhoto(lp)) => {
                    assert_eq!(lp.file_id, FileId("lp1".to_owned()));
                    assert_eq!(lp.file_unique_id, FileUniqueId("lpu1".to_owned()));
                }
                other => panic!("expected LivePhoto variant, got {other:?}"),
            }
        }
    }

    #[test]
    fn overlapping_variants_ignore_json_key_order() {
        let doc_before_anim = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "document": { "file_id": "d1", "file_unique_id": "du1" },
            "animation": { "file_id": "a1", "file_unique_id": "au1", "width": 100, "height": 100, "duration": 1, "mime_type": "video/mp4" }
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(doc_before_anim).unwrap();
        assert!(matches!(info.kind, Some(ExternalReplyInfoKind::Animation(_))));

        let loc_before_venue = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "location": { "latitude": 1.0, "longitude": 2.0 },
            "venue": { "location": { "latitude": 1.0, "longitude": 2.0 }, "title": "T", "address": "A" }
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(loc_before_venue).unwrap();
        assert!(matches!(info.kind, Some(ExternalReplyInfoKind::Venue(_))));
    }

    #[test]
    fn malformed_lower_precedence_field_does_not_fail_primary_variant() {
        let json = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "live_photo": {
                "file_id": "lp1",
                "file_unique_id": "lpu1",
                "width": 640,
                "height": 480,
                "duration": 2
            },
            "photo": "unexpected-legacy-shape"
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(json).unwrap();
        assert!(matches!(info.kind, Some(ExternalReplyInfoKind::LivePhoto(_))));
    }

    #[test]
    fn live_photo_falls_back_to_sibling_photo_when_nested_photo_omitted() {
        let json = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "live_photo": {
                "file_id": "lp1",
                "file_unique_id": "lpu1",
                "width": 640,
                "height": 480,
                "duration": 2
            },
            "photo": [
                { "file_id": "top-p1", "file_unique_id": "top-pu1", "width": 640, "height": 480 }
            ]
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(json).unwrap();
        match info.kind {
            Some(ExternalReplyInfoKind::LivePhoto(lp)) => {
                let photo = lp.photo.expect("expected sibling photo fallback");
                assert_eq!(photo[0].file.id, FileId("top-p1".to_owned()));
            }
            other => panic!("expected LivePhoto variant, got {other:?}"),
        }
    }

    #[test]
    fn bot_api_10_4_widget_external_reply() {
        use crate::types::WidgetId;

        let json = r#"{
            "origin": { "type": "user", "date": 1787600000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "widget": {
                "id": "w-ext-1",
                "width": 250,
                "height": 150,
                "html": "<p>Widget</p>",
                "public_data": "pub",
                "chat_data": "chat"
            }
        }"#;
        let parsed: ExternalReplyInfo = serde_json::from_str(json).unwrap();
        match &parsed.kind {
            Some(ExternalReplyInfoKind::Widget(w)) => {
                assert_eq!(w.id, Some(WidgetId("w-ext-1".into())));
                assert_eq!(w.html, "<p>Widget</p>");
            }
            other => panic!("expected Widget variant, got {other:?}"),
        }
        let roundtrip: ExternalReplyInfo =
            serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
        assert_eq!(roundtrip, parsed);
    }

    #[test]
    fn streaming_deser_handles_reverse_order_fallback_nulls_and_headers() {
        let photo_before_live_photo = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "photo": [
                { "file_id": "top-p2", "file_unique_id": "top-pu2", "width": 640, "height": 480 }
            ],
            "live_photo": {
                "file_id": "lp2",
                "file_unique_id": "lpu2",
                "width": 640,
                "height": 480,
                "duration": 2
            }
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(photo_before_live_photo).unwrap();
        match info.kind {
            Some(ExternalReplyInfoKind::LivePhoto(lp)) => {
                let photo = lp.photo.expect("expected reverse-order sibling photo fallback");
                assert_eq!(photo[0].file.id, FileId("top-p2".to_owned()));
            }
            other => panic!("expected LivePhoto variant, got {other:?}"),
        }

        let malformed_before_primary = [
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "photo": "unexpected-legacy-shape",
                "live_photo": {
                    "file_id": "lp3",
                    "file_unique_id": "lpu3",
                    "width": 640,
                    "height": 480,
                    "duration": 2
                }
            }"#,
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "document": "broken-doc",
                "animation": { "file_id": "a1", "file_unique_id": "au1", "width": 100, "height": 100, "duration": 1, "mime_type": "video/mp4" }
            }"#,
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "location": 12345,
                "venue": { "location": { "latitude": 1.0, "longitude": 2.0 }, "title": "T", "address": "A" }
            }"#,
            r#"{
                "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
                "poll": false,
                "contact": { "phone_number": "123", "first_name": "A" }
            }"#,
        ];
        assert!(matches!(
            serde_json::from_str::<ExternalReplyInfo>(malformed_before_primary[0]).unwrap().kind,
            Some(ExternalReplyInfoKind::LivePhoto(_))
        ));
        assert!(matches!(
            serde_json::from_str::<ExternalReplyInfo>(malformed_before_primary[1]).unwrap().kind,
            Some(ExternalReplyInfoKind::Animation(_))
        ));
        assert!(matches!(
            serde_json::from_str::<ExternalReplyInfo>(malformed_before_primary[2]).unwrap().kind,
            Some(ExternalReplyInfoKind::Venue(_))
        ));
        assert!(matches!(
            serde_json::from_str::<ExternalReplyInfo>(malformed_before_primary[3]).unwrap().kind,
            Some(ExternalReplyInfoKind::Contact(_))
        ));

        let null_higher_precedence = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "animation": null,
            "document": { "file_id": "d1", "file_unique_id": "du1" }
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(null_higher_precedence).unwrap();
        assert!(matches!(info.kind, Some(ExternalReplyInfoKind::Document(_))));

        let headers_only = r#"{
            "origin": { "type": "user", "date": 1778200000, "sender_user": { "id": 1, "is_bot": false, "first_name": "A" } },
            "chat": { "id": -1001, "title": "Supergroup", "type": "supergroup" },
            "message_id": 42,
            "link_preview_options": { "is_disabled": true },
            "has_media_spoiler": false
        }"#;
        let info: ExternalReplyInfo = serde_json::from_str(headers_only).unwrap();
        assert_eq!(info.message_id, Some(MessageId(42)));
        assert!(info.chat.is_some());
        assert!(info.link_preview_options.is_some());
        assert!(!info.has_media_spoiler);
        assert!(info.kind.is_none());
    }
}
