//! Additions to multiple [`payloads`].
//!
//! [`payloads`]: teloxide_core::payloads

use teloxide_core::{payloads::*, types::*};

macro_rules! impl_request_reply_ext {
    ($(($t:ty, $trait:path)),*) => {
        $(
            impl<T> RequestReplyExt<$t> for T
            where
                T: $trait
            {
                fn reply_to<M>(self, message_id: M) -> Self
                where
                    M: Into<MessageId>,
                    Self: Sized,
                {
                    self.reply_parameters(ReplyParameters::new(message_id.into()))
                }
            }
        )*
    };
}

macro_rules! impl_request_link_preview_ext {
    ($(($t:ty, $trait:path)),*) => {
        $(
            impl<T> RequestLinkPreviewExt<$t> for T
            where
                T: $trait
            {
                fn disable_link_preview(self, is_disabled: bool) -> Self
                where
                    Self: Sized
                {
                    let link_preview_options = LinkPreviewOptions {
                        is_disabled,
                        url: None,
                        prefer_small_media: false,
                        prefer_large_media: false,
                        show_above_text: false,
                    };
                    self.link_preview_options(link_preview_options)
                }
            }
        )*
    };
}

/// `.reply_to(msg)` syntax sugar for requests.
pub trait RequestReplyExt<P> {
    /// Replaces `.reply_parameters(ReplyParameters::new(msg.id))`
    /// with `.reply_to(msg.id)` or `.reply_to(msg)`
    fn reply_to<M>(self, message_id: M) -> Self
    where
        M: Into<MessageId>,
        Self: Sized;
}

/// `.disable_link_preview(is_disabled)` syntax sugar for requests.
pub trait RequestLinkPreviewExt<P> {
    /// Replaces
    /// `.link_preview_options(LinkPreviewOptions {
    ///     is_disabled: true,
    ///     url: None,
    ///     prefer_small_media: false,
    ///     prefer_large_media: false,
    ///     show_above_text: false
    /// };)`
    ///
    /// with `.disable_link_preview(true)`.
    fn disable_link_preview(self, is_disabled: bool) -> Self
    where
        Self: Sized;
}

// NOTE: struct in (struct, trait) is mandatory, as well as the blank <P>
// generic in Request*Ext traits.
// Or you will get `error[E0119]: conflicting implementations of trait`.
// This is a Rust issue. See:
// https://github.com/rust-lang/rust/issues/20400
// https://github.com/rust-lang/rfcs/pull/1672

impl_request_reply_ext! {
    (SendDice, SendDiceSetters),
    (SendInvoice, SendInvoiceSetters),
    (SendPoll, SendPollSetters),
    (SendChecklist, SendChecklistSetters),
    (SendContact, SendContactSetters),
    (SendGame, SendGameSetters),
    (SendVenue, SendVenueSetters),
    (SendLocation, SendLocationSetters),
    (CopyMessage, CopyMessageSetters),
    (SendMessage, SendMessageSetters),
    (SendRichMessage, SendRichMessageSetters),
    (SendWidget, SendWidgetSetters),
    (SendSharedWidget, SendSharedWidgetSetters),
    (SendSticker, SendStickerSetters),
    (SendMediaGroup, SendMediaGroupSetters),
    (SendPaidMedia, SendPaidMediaSetters),
    (SendAnimation, SendAnimationSetters),
    (SendVideoNote, SendVideoNoteSetters),
    (SendVideo, SendVideoSetters),
    (SendDocument, SendDocumentSetters),
    (SendAudio, SendAudioSetters),
    (SendVoice, SendVoiceSetters),
    (SendLivePhoto, SendLivePhotoSetters),
    (SendPhoto, SendPhotoSetters)
}

impl_request_link_preview_ext! {
    (SendMessage, SendMessageSetters),
    (EditMessageText, EditMessageTextSetters),
    (EditMessageTextInline, EditMessageTextInlineSetters),
    (EditEphemeralMessageText, EditEphemeralMessageTextSetters)
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;

    use super::*;
    use teloxide_core::{prelude::*, Bot};

    #[test]
    fn test_reply_to() {
        let bot = Bot::new("TOKEN");

        let real_reply_req = bot
            .send_message(ChatId(1234), "test")
            .reply_parameters(ReplyParameters::new(MessageId(1)));
        let sugar_reply_req = bot.send_message(ChatId(1234), "test").reply_to(MessageId(1));

        assert_eq!(real_reply_req.deref(), sugar_reply_req.deref())
    }

    #[test]
    fn test_reply_to_multipart() {
        let bot = Bot::new("TOKEN");
        let document = InputFile::memory("hello world!");

        let real_reply_req = bot
            .send_document(ChatId(1234), document.clone())
            .reply_parameters(ReplyParameters::new(MessageId(1)));
        let sugar_reply_req = bot.send_document(ChatId(1234), document).reply_to(MessageId(1));

        assert_eq!(
            real_reply_req.deref().reply_parameters,
            sugar_reply_req.deref().reply_parameters
        )
    }

    #[test]
    #[cfg(feature = "trace-adaptor")]
    fn test_reply_to_adaptors() {
        use teloxide_core::{adaptors::trace::Settings, requests::HasPayload};

        let bot = Bot::new("TOKEN").trace(Settings::empty()).parse_mode(ParseMode::Html);

        let real_reply_req = bot
            .send_message(ChatId(1234), "test")
            .reply_parameters(ReplyParameters::new(MessageId(1)));
        let sugar_reply_req = bot.send_message(ChatId(1234), "test").reply_to(MessageId(1));

        assert_eq!(
            real_reply_req.payload_ref().payload_ref().reply_parameters,
            sugar_reply_req.payload_ref().payload_ref().reply_parameters
        )
    }

    #[test]
    fn test_disable_link_preview() {
        let link_preview_options = LinkPreviewOptions {
            is_disabled: true,
            url: None,
            prefer_small_media: false,
            prefer_large_media: false,
            show_above_text: false,
        };
        let bot = Bot::new("TOKEN");

        let real_link_req =
            bot.send_message(ChatId(1234), "test").link_preview_options(link_preview_options);
        let sugar_link_req = bot.send_message(ChatId(1234), "test").disable_link_preview(true);

        assert_eq!(real_link_req.deref(), sugar_link_req.deref())
    }

    #[test]
    #[cfg(feature = "trace-adaptor")]
    fn test_disable_link_preview_adaptors() {
        use teloxide_core::{adaptors::trace::Settings, requests::HasPayload};

        let link_preview_options = LinkPreviewOptions {
            is_disabled: true,
            url: None,
            prefer_small_media: false,
            prefer_large_media: false,
            show_above_text: false,
        };
        let bot = Bot::new("TOKEN").trace(Settings::empty()).parse_mode(ParseMode::Html);

        let real_link_req =
            bot.send_message(ChatId(1234), "test").link_preview_options(link_preview_options);
        let sugar_link_req = bot.send_message(ChatId(1234), "test").disable_link_preview(true);

        assert_eq!(
            real_link_req.payload_ref().payload_ref().link_preview_options,
            sugar_link_req.payload_ref().payload_ref().link_preview_options
        )
    }

    #[test]
    fn test_reply_to_send_live_photo() {
        let bot = Bot::new("TOKEN");
        let lp = InputFile::memory("video");
        let photo = InputFile::memory("photo");

        let real = bot
            .send_live_photo(ChatId(1234), lp.clone(), photo.clone())
            .reply_parameters(ReplyParameters::new(MessageId(99)));
        let sugar = bot.send_live_photo(ChatId(1234), lp, photo).reply_to(MessageId(99));

        assert_eq!(real.deref().reply_parameters, sugar.deref().reply_parameters);
    }

    #[test]
    fn test_reply_to_send_rich_message() {
        let bot = Bot::new("TOKEN");
        let rich = InputRichMessage::markdown("Hello");

        let real = bot
            .send_rich_message(ChatId(1234), rich.clone())
            .reply_parameters(ReplyParameters::new(MessageId(77)));
        let sugar = bot.send_rich_message(ChatId(1234), rich).reply_to(MessageId(77));

        assert_eq!(real.deref().reply_parameters, sugar.deref().reply_parameters);
    }

    #[test]
    fn test_reply_to_send_widget_and_shared_widget() {
        let bot = Bot::new("TOKEN");
        let chat = ChatId(1);
        let msg = 99;

        let widget_real = bot
            .send_widget(chat, "<p>Hi</p>")
            .reply_parameters(ReplyParameters::new(MessageId(msg)));
        let widget_sugar = bot.send_widget(chat, "<p>Hi</p>").reply_to(MessageId(msg));
        assert_eq!(widget_real.deref().reply_parameters, widget_sugar.deref().reply_parameters);

        let shared_real = bot
            .send_shared_widget(chat, crate::types::WidgetId("w-1".into()))
            .reply_parameters(ReplyParameters::new(MessageId(msg)));
        let shared_sugar = bot
            .send_shared_widget(chat, crate::types::WidgetId("w-1".into()))
            .reply_to(MessageId(msg));
        assert_eq!(shared_real.deref().reply_parameters, shared_sugar.deref().reply_parameters);
    }

    #[test]
    fn test_reply_to_send_checklist_and_paid_media() {
        let bot = Bot::new("TOKEN");
        let chat = ChatId(1);
        let msg = MessageId(42);

        let checklist = InputChecklist {
            title: "Tasks".into(),
            parse_mode: None,
            title_entities: None,
            tasks: vec![InputChecklistTask {
                id: ChecklistTaskId(1),
                text: "Item".into(),
                parse_mode: None,
                text_entities: None,
            }],
            others_can_add_tasks: false,
            others_can_mark_tasks_as_done: false,
        };
        let bc = BusinessConnectionId("bc-1".into());
        let checklist_real = bot
            .send_checklist(bc.clone(), chat, checklist.clone())
            .reply_parameters(ReplyParameters::new(msg));
        let checklist_sugar = bot.send_checklist(bc, chat, checklist).reply_to(msg);
        assert_eq!(
            checklist_real.deref().reply_parameters,
            checklist_sugar.deref().reply_parameters
        );

        let media =
            [InputPaidMedia::Photo(InputPaidMediaPhoto::new(InputFile::file_id("photo-1".into())))];
        let paid_real = bot
            .send_paid_media(chat, 10, media.clone())
            .reply_parameters(ReplyParameters::new(msg));
        let paid_sugar = bot.send_paid_media(chat, 10, media).reply_to(msg);
        assert_eq!(paid_real.deref().reply_parameters, paid_sugar.deref().reply_parameters);
    }
}
