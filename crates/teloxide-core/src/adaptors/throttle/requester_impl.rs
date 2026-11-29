use std::sync::Arc;

use url::Url;

use crate::{
    adaptors::{throttle::ThrottlingRequest, Throttle},
    errors::AsResponseParameters,
    requests::Requester,
    types::*,
};

fn ephemeral_send_chat_id(
    chat_id: &Recipient,
    ephemeral: Option<&EphemeralMessageParameters>,
) -> Option<super::ChatIdHash> {
    if ephemeral.is_some_and(|params| params.receiver_user_id().is_none()) {
        return None;
    }
    Some(chat_id.into())
}

macro_rules! f_ephemeral {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        ThrottlingRequest {
            request: Arc::new($this.inner().$m($($arg),*)),
            chat_id: |payload| {
                ephemeral_send_chat_id(&payload.chat_id, payload.ephemeral_message_parameters.as_ref())
            },
            worker: $this.queue.clone(),
        }
    };
}

macro_rules! f {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        ThrottlingRequest {
            request: Arc::new($this.inner().$m($($arg),*)),
            chat_id: |payload| Some((&payload.chat_id).into()),
            worker: $this.queue.clone(),
        }
    };
}

macro_rules! fty {
    ($T:ident) => {
        ThrottlingRequest<B::$T>
    };
}

macro_rules! fid {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        $this.inner().$m($($arg),*)
    };
}

macro_rules! ftyid {
    ($T:ident) => {
        B::$T
    };
}

impl<B: Requester> Requester for Throttle<B>
where
    B::Err: AsResponseParameters,

    B::SendMessage: Clone + Send + Sync + 'static,
    B::SendRichMessage: Clone + Send + Sync + 'static,
    B::ForwardMessage: Clone + Send + Sync + 'static,
    B::ForwardMessages: Clone + Send + Sync + 'static,
    B::CopyMessage: Clone + Send + Sync + 'static,
    B::CopyMessages: Clone + Send + Sync + 'static,
    B::SendPhoto: Clone + Send + Sync + 'static,
    B::SendLivePhoto: Clone + Send + Sync + 'static,
    B::SendAudio: Clone + Send + Sync + 'static,
    B::SendDocument: Clone + Send + Sync + 'static,
    B::SendVideo: Clone + Send + Sync + 'static,
    B::SendAnimation: Clone + Send + Sync + 'static,
    B::SendVoice: Clone + Send + Sync + 'static,
    B::SendVideoNote: Clone + Send + Sync + 'static,
    B::SendPaidMedia: Clone + Send + Sync + 'static,
    B::SendMediaGroup: Clone + Send + Sync + 'static,
    B::SendLocation: Clone + Send + Sync + 'static,
    B::SendVenue: Clone + Send + Sync + 'static,
    B::SendContact: Clone + Send + Sync + 'static,
    B::SendPoll: Clone + Send + Sync + 'static,
    B::SendChecklist: Clone + Send + Sync + 'static,
    B::SendDice: Clone + Send + Sync + 'static,
    B::SendSticker: Clone + Send + Sync + 'static,
    B::SendInvoice: Clone + Send + Sync + 'static,
    B::SendGame: Clone + Send + Sync + 'static,
    B::SendWidget: Clone + Send + Sync + 'static,
    B::SendSharedWidget: Clone + Send + Sync + 'static,
{
    type Err = B::Err;

    requester_forward! {
        send_message,
        send_rich_message,
        send_photo,
        send_live_photo,
        send_audio,
        send_document,
        send_video,
        send_animation,
        send_voice,
        send_video_note,
        send_location,
        send_venue,
        send_contact,
        send_sticker
        => f_ephemeral, fty
    }

    requester_forward! {
        forward_message,
        forward_messages,
        copy_message,
        copy_messages,
        send_paid_media,
        send_media_group,
        send_poll,
        send_checklist,
        send_dice,
        send_invoice,
        send_game,
        send_widget,
        send_shared_widget
        => f, fty
    }

    requester_forward! {
        get_me,
        log_out,
        close,
        get_updates,
        set_webhook,
        delete_webhook,
        get_webhook_info,
        edit_message_live_location,
        edit_message_live_location_inline,
        stop_message_live_location,
        stop_message_live_location_inline,
        edit_message_checklist,
        send_chat_action,
        set_message_reaction,
        delete_all_message_reactions,
        delete_message_reaction,
        get_user_profile_photos,
        get_user_profile_audios,
        set_user_emoji_status,
        get_file,
        kick_chat_member,
        ban_chat_member,
        unban_chat_member,
        restrict_chat_member,
        promote_chat_member,
        set_chat_administrator_custom_title,
        set_chat_member_tag,
        ban_chat_sender_chat,
        unban_chat_sender_chat,
        set_chat_permissions,
        export_chat_invite_link,
        create_chat_invite_link,
        edit_chat_invite_link,
        create_chat_subscription_invite_link,
        edit_chat_subscription_invite_link,
        revoke_chat_invite_link,
        set_chat_photo,
        delete_chat_photo,
        set_chat_title,
        set_chat_description,
        pin_chat_message,
        unpin_chat_message,
        unpin_all_chat_messages,
        leave_chat,
        get_chat,
        get_chat_administrators,
        get_chat_members_count,
        get_chat_member_count,
        get_chat_member,
        set_chat_sticker_set,
        delete_chat_sticker_set,
        get_forum_topic_icon_stickers,
        create_forum_topic,
        edit_forum_topic,
        close_forum_topic,
        reopen_forum_topic,
        delete_forum_topic,
        unpin_all_forum_topic_messages,
        edit_general_forum_topic,
        close_general_forum_topic,
        reopen_general_forum_topic,
        hide_general_forum_topic,
        unhide_general_forum_topic,
        unpin_all_general_forum_topic_messages,
        answer_callback_query,
        answer_widget_query,
        get_user_chat_boosts,
        set_my_commands,
        get_business_connection,
        get_my_commands,
        set_my_profile_photo,
        remove_my_profile_photo,
        set_my_name,
        get_my_name,
        set_my_description,
        get_my_description,
        set_my_short_description,
        get_my_short_description,
        set_chat_menu_button,
        get_chat_menu_button,
        set_my_settings,
        set_my_default_administrator_rights,
        get_my_default_administrator_rights,
        delete_my_commands,
        answer_inline_query,
        answer_web_app_query,
        answer_guest_query,
        save_prepared_inline_message,
        save_prepared_keyboard_button,
        get_managed_bot_token,
        replace_managed_bot_token,
        get_managed_bot_access_settings,
        set_managed_bot_access_settings,
        get_user_personal_chat_messages,
        // Streaming drafts are temporary 30-second previews; keep them unthrottled
        // so live generation updates are not stalled behind the per-chat message queue.
        send_message_draft,
        send_rich_message_draft,
        answer_chat_join_request_query,
        send_chat_join_request_web_app,
        edit_message_text,
        edit_message_text_inline,
        edit_message_caption,
        edit_message_caption_inline,
        edit_message_media,
        edit_message_media_inline,
        edit_message_reply_markup,
        edit_message_reply_markup_inline,
        edit_message_widget_data,
        edit_message_widget_data_inline,
        edit_shared_widget_data,
        stop_poll,
        approve_suggested_post,
        decline_suggested_post,
        edit_ephemeral_message_text,
        edit_ephemeral_message_media,
        edit_ephemeral_message_caption,
        edit_ephemeral_message_reply_markup,
        delete_ephemeral_message,
        delete_message,
        delete_messages,
        get_sticker_set,
        get_custom_emoji_stickers,
        upload_sticker_file,
        create_new_sticker_set,
        add_sticker_to_set,
        set_sticker_position_in_set,
        delete_sticker_from_set,
        replace_sticker_in_set,
        set_sticker_set_thumbnail,
        set_custom_emoji_sticker_set_thumbnail,
        set_sticker_set_title,
        delete_sticker_set,
        set_sticker_emoji_list,
        set_sticker_keywords,
        set_sticker_mask_position,
        get_available_gifts,
        get_unique_gift,
        get_chat_share_theme_backdrops,
        send_gift,
        send_gift_chat,
        get_user_gifts,
        get_chat_gifts,
        gift_premium_subscription,
        verify_user,
        verify_chat,
        remove_user_verification,
        remove_chat_verification,
        read_business_message,
        delete_business_messages,
        set_business_account_name,
        set_business_account_username,
        set_business_account_bio,
        set_business_account_profile_photo,
        remove_business_account_profile_photo,
        set_business_account_gift_settings,
        get_business_account_star_balance,
        transfer_business_account_stars,
        get_business_account_gifts,
        convert_gift_to_stars,
        delete_business_account_gift,
        upgrade_gift,
        transfer_gift,
        post_story,
        edit_story,
        delete_story,
        repost_story,
        answer_shipping_query,
        create_invoice_link,
        answer_pre_checkout_query,
        get_my_star_balance,
        get_star_transactions,
        refund_star_payment,
        edit_user_star_subscription,
        set_passport_data_errors,
        set_game_score,
        set_game_score_inline,
        approve_chat_join_request,
        decline_chat_join_request,
        get_game_high_scores
        => fid, ftyid
    }
}

download_forward! {
    B
    Throttle<B>
    { this => this.inner() }
}

#[cfg(test)]
mod tests {
    use crate::{
        adaptors::{throttle::Limits, Throttle},
        payloads::{
            SendAnimationSetters, SendAudioSetters, SendContactSetters, SendDocumentSetters,
            SendLivePhotoSetters, SendLocationSetters, SendMessageDraftSetters, SendMessageSetters,
            SendPhotoSetters, SendRichMessageSetters, SendStickerSetters, SendVenueSetters,
            SendVideoNoteSetters, SendVideoSetters, SendVoiceSetters,
        },
        requests::{HasPayload, Requester},
        types::{ChatId, DraftId, EphemeralMessageParameters, InputFile, InputRichMessage, UserId},
        Bot,
    };

    #[test]
    fn send_message_uses_the_chat_only_when_the_payload_targets_it() {
        let (bot, _worker) = Throttle::new(Bot::new("test-token"), Limits::default());
        let chat = ChatId(-123);
        let request = bot.send_message(chat, "Settings");
        assert_eq!((request.chat_id)(request.payload_ref()), Some((&chat).into()));

        let callback = EphemeralMessageParameters::for_callback("12345".into());
        let request = request.ephemeral_message_parameters(callback.clone());
        assert_eq!((request.chat_id)(request.payload_ref()), None);

        let request =
            request.ephemeral_message_parameters(callback.with_receiver_user_id(UserId(42)));
        assert_eq!((request.chat_id)(request.payload_ref()), Some((&chat).into()));
    }

    #[test]
    fn send_message_draft_is_unthrottled() {
        let (bot, _worker) = Throttle::new(Bot::new("test-token"), Limits::default());
        let chat = ChatId(987654);
        let request: crate::requests::JsonRequest<crate::payloads::SendMessageDraft> =
            bot.send_message_draft(chat, DraftId(7)).text("Streaming...");
        assert_eq!(request.payload_ref().chat_id, chat);
    }

    #[test]
    fn send_live_photo_uses_chat_id_hash() {
        let (bot, _worker) = Throttle::new(Bot::new("test-token"), Limits::default());
        let chat = ChatId(-10042);
        let request = bot.send_live_photo(
            chat,
            InputFile::file_id("lp".into()),
            InputFile::file_id("p".into()),
        );
        assert_eq!((request.chat_id)(request.payload_ref()), Some((&chat).into()));
    }

    #[test]
    fn send_rich_message_uses_chat_id_hash_and_draft_is_unthrottled() {
        let (bot, _worker) = Throttle::new(Bot::new("test-token"), Limits::default());
        let chat = ChatId(-10077);
        let rich = bot.send_rich_message(chat, InputRichMessage::markdown("Hi"));
        assert_eq!((rich.chat_id)(rich.payload_ref()), Some((&chat).into()));

        let draft: crate::requests::JsonRequest<crate::payloads::SendRichMessageDraft> =
            bot.send_rich_message_draft(ChatId(42), DraftId(3), InputRichMessage::markdown("..."));
        assert_eq!(draft.payload_ref().chat_id, ChatId(42));
    }

    #[test]
    fn all_14_ephemeral_capable_sends_share_callback_throttle_key_behavior() {
        let (bot, _worker) = Throttle::new(Bot::new("test-token"), Limits::default());
        let chat = ChatId(-10088);
        let expected = Some((&crate::types::Recipient::from(chat)).into());
        let cb = EphemeralMessageParameters::for_callback("cb-1".into());
        let cb_user = cb.clone().with_receiver_user_id(UserId(9));

        macro_rules! check_ephemeral_throttle {
            ($req_expr:expr) => {{
                let regular = $req_expr;
                assert_eq!((regular.chat_id)(regular.payload_ref()), expected);

                let callback_only = $req_expr.ephemeral_message_parameters(cb.clone());
                assert_eq!((callback_only.chat_id)(callback_only.payload_ref()), None);

                let with_user = $req_expr.ephemeral_message_parameters(cb_user.clone());
                assert_eq!((with_user.chat_id)(with_user.payload_ref()), expected);
            }};
        }

        check_ephemeral_throttle!(bot.send_message(chat, "hi"));
        check_ephemeral_throttle!(bot.send_rich_message(chat, InputRichMessage::markdown("hi")));
        check_ephemeral_throttle!(bot.send_photo(chat, InputFile::file_id("p".into())));
        check_ephemeral_throttle!(bot.send_live_photo(
            chat,
            InputFile::file_id("lv".into()),
            InputFile::file_id("lp".into())
        ));
        check_ephemeral_throttle!(bot.send_audio(chat, InputFile::file_id("a".into())));
        check_ephemeral_throttle!(bot.send_document(chat, InputFile::file_id("d".into())));
        check_ephemeral_throttle!(bot.send_video(chat, InputFile::file_id("v".into())));
        check_ephemeral_throttle!(bot.send_animation(chat, InputFile::file_id("an".into())));
        check_ephemeral_throttle!(bot.send_voice(chat, InputFile::file_id("vo".into())));
        check_ephemeral_throttle!(bot.send_video_note(chat, InputFile::file_id("vn".into())));
        check_ephemeral_throttle!(bot.send_location(chat, 1.0, 2.0));
        check_ephemeral_throttle!(bot.send_venue(chat, 1.0, 2.0, "T", "A"));
        check_ephemeral_throttle!(bot.send_contact(chat, "+123456", "Ada"));
        check_ephemeral_throttle!(bot.send_sticker(chat, InputFile::file_id("st".into())));

        let widget_req = bot.send_widget(chat, "<b>Hi</b>");
        assert_eq!((widget_req.chat_id)(widget_req.payload_ref()), expected);

        let shared_widget_req = bot.send_shared_widget(chat, crate::types::WidgetId("w-1".into()));
        assert_eq!((shared_widget_req.chat_id)(shared_widget_req.payload_ref()), expected);
    }
}
