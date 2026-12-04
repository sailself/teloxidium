use std::{
    future::IntoFuture,
    pin::Pin,
    sync::{Arc, RwLock},
};

use futures::{
    future,
    future::{ok, Ready},
    task::{Context, Poll},
    Future,
};
use url::Url;

use crate::{
    payloads::GetMe,
    requests::{HasPayload, Output, Request, Requester},
    types::*,
};

#[derive(Clone, Debug, Default)]
struct CacheState {
    epoch: u64,
    me: Option<Me>,
}

/// `get_me` cache.
///
/// Bot's user is hardly ever changed, so sometimes it's reasonable to cache
/// response from `get_me` method. Successful [`Requester::set_my_settings`] and
/// [`Requester::set_my_name`] calls through this adaptor invalidate the cached
/// `Me` automatically.
#[derive(Clone, Debug)]
pub struct CacheMe<B> {
    bot: B,
    me: Arc<RwLock<CacheState>>,
}

impl<B> CacheMe<B> {
    /// Creates new cache.
    ///
    /// Note: it's recommended to use [`RequesterExt::cache_me`] instead.
    ///
    /// [`RequesterExt::cache_me`]: crate::requests::RequesterExt::cache_me
    pub fn new(bot: B) -> CacheMe<B> {
        Self { bot, me: Arc::new(RwLock::new(CacheState::default())) }
    }

    /// Allows to access inner bot
    pub fn inner(&self) -> &B {
        &self.bot
    }

    /// Unwraps inner bot
    pub fn into_inner(self) -> B {
        self.bot
    }

    /// Clear cache.
    ///
    /// Returns cached response from `get_me`, if it was cached.
    ///
    /// Note: this replaces the handle's cache cell so this will **not** clear
    /// cache of clones of `self`, and any in-flight or previously constructed
    /// `set_my_settings` / `set_my_name` requests remain bound to the previous
    /// cache cell.
    pub fn clear(&mut self) -> Option<Me> {
        let previous = self.me.read().unwrap_or_else(|e| e.into_inner()).me.clone();
        self.me = Arc::new(RwLock::new(CacheState::default()));
        previous
    }
}

macro_rules! f {
    ($m:ident $this:ident ($($arg:ident : $T:ty),*)) => {
        $this.inner().$m($($arg),*)
    };
}

macro_rules! fty {
    ($T:ident) => {
        B::$T
    };
}

impl<B> Requester for CacheMe<B>
where
    B: Requester,
{
    type Err = B::Err;

    type GetMe = CachedMeRequest<B::GetMe>;

    fn get_me(&self) -> Self::GetMe {
        let state = self.me.read().unwrap_or_else(|e| e.into_inner());
        match &state.me {
            Some(me) => CachedMeRequest(Inner::Ready(me.clone()), GetMe::new()),
            None => CachedMeRequest(
                Inner::Pending(self.bot.get_me(), Arc::clone(&self.me), state.epoch),
                GetMe::new(),
            ),
        }
    }

    type SetMySettings = ClearMeRequest<B::SetMySettings>;

    fn set_my_settings(&self) -> Self::SetMySettings {
        ClearMeRequest(self.bot.set_my_settings(), Arc::clone(&self.me))
    }

    type SetMyName = ClearMeRequest<B::SetMyName>;

    fn set_my_name(&self) -> Self::SetMyName {
        ClearMeRequest(self.bot.set_my_name(), Arc::clone(&self.me))
    }

    requester_forward! {
        log_out,
        close,
        get_updates,
        set_webhook,
        delete_webhook,
        get_webhook_info,
        forward_message,
        forward_messages,
        copy_message,
        copy_messages,
        send_message,
        send_rich_message,
        send_widget,
        send_shared_widget,
        send_rich_message_draft,
        answer_chat_join_request_query,
        send_chat_join_request_web_app,
        send_message_draft,
        send_photo,
        send_live_photo,
        send_audio,
        send_document,
        send_video,
        send_animation,
        send_voice,
        send_video_note,
        send_paid_media,
        send_media_group,
        send_location,
        edit_message_live_location,
        edit_message_live_location_inline,
        stop_message_live_location,
        stop_message_live_location_inline,
        edit_message_checklist,
        send_venue,
        send_contact,
        send_poll,
        send_checklist,
        send_dice,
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
        get_user_chat_boosts,
        set_my_commands,
        get_business_connection,
        get_my_commands,
        set_my_profile_photo,
        remove_my_profile_photo,
        get_my_name,
        set_my_description,
        get_my_description,
        set_my_short_description,
        get_my_short_description,
        set_chat_menu_button,
        get_chat_menu_button,
        set_my_default_administrator_rights,
        get_my_default_administrator_rights,
        delete_my_commands,
        answer_inline_query,
        answer_web_app_query,
        answer_guest_query,
        answer_widget_query,
        save_prepared_inline_message,
        save_prepared_keyboard_button,
        get_managed_bot_token,
        replace_managed_bot_token,
        get_managed_bot_access_settings,
        set_managed_bot_access_settings,
        get_user_personal_chat_messages,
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
        send_sticker,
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
        send_invoice,
        create_invoice_link,
        answer_shipping_query,
        answer_pre_checkout_query,
        get_my_star_balance,
        get_star_transactions,
        refund_star_payment,
        edit_user_star_subscription,
        set_passport_data_errors,
        send_game,
        set_game_score,
        set_game_score_inline,
        get_game_high_scores,
        approve_chat_join_request,
        decline_chat_join_request
        => f, fty
    }
}

download_forward! {
    B
    CacheMe<B>
    { this => this.inner() }
}

#[must_use = "Requests are lazy and do nothing unless sent"]
pub struct CachedMeRequest<R: Request<Payload = GetMe>>(Inner<R>, GetMe);

enum Inner<R: Request<Payload = GetMe>> {
    Ready(Me),
    Pending(R, Arc<RwLock<CacheState>>, u64),
}

impl<R> Request for CachedMeRequest<R>
where
    R: Request<Payload = GetMe>,
{
    type Err = R::Err;
    type Send = Send<R>;
    type SendRef = SendRef<R>;

    fn send(self) -> Self::Send {
        let fut = match self.0 {
            Inner::Ready(me) => future::Either::Left(ok(me)),
            Inner::Pending(req, cell, epoch) => {
                future::Either::Right(Init(req.send(), cell, epoch))
            }
        };
        Send(fut)
    }

    fn send_ref(&self) -> Self::SendRef {
        let fut = match &self.0 {
            Inner::Ready(me) => future::Either::Left(ok(me.clone())),
            Inner::Pending(req, cell, epoch) => {
                future::Either::Right(Init(req.send_ref(), Arc::clone(cell), *epoch))
            }
        };
        SendRef(fut)
    }
}

impl<R: Request<Payload = GetMe>> HasPayload for CachedMeRequest<R> {
    type Payload = GetMe;

    fn payload_mut(&mut self) -> &mut Self::Payload {
        &mut self.1
    }

    fn payload_ref(&self) -> &Self::Payload {
        &self.1
    }
}

impl<R: Request<Payload = GetMe>> IntoFuture for CachedMeRequest<R> {
    type Output = Result<Me, R::Err>;
    type IntoFuture = Send<R>;

    fn into_future(self) -> Self::IntoFuture {
        self.send()
    }
}

type ReadyMe<Err> = Ready<Result<Me, Err>>;

#[pin_project::pin_project]
pub struct Send<R: Request<Payload = GetMe>>(#[pin] future::Either<ReadyMe<R::Err>, Init<R::Send>>);

impl<R: Request<Payload = GetMe>> Future for Send<R> {
    type Output = Result<Me, R::Err>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        this.0.poll(cx)
    }
}

#[pin_project::pin_project]
pub struct SendRef<R: Request<Payload = GetMe>>(
    #[pin] future::Either<ReadyMe<R::Err>, Init<R::SendRef>>,
);

impl<R: Request<Payload = GetMe>> Future for SendRef<R> {
    type Output = Result<Me, R::Err>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        this.0.poll(cx)
    }
}

#[pin_project::pin_project]
struct Init<F>(#[pin] F, Arc<RwLock<CacheState>>, u64);

impl<F: Future<Output = Result<Me, E>>, E> Future for Init<F> {
    type Output = Result<Me, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        match this.0.poll(cx) {
            Poll::Ready(Ok(ok)) => {
                let mut state = this.1.write().unwrap_or_else(|e| e.into_inner());
                if state.epoch == *this.2 {
                    state.me = Some(ok.clone());
                }
                Poll::Ready(Ok(ok))
            }
            poll @ Poll::Ready(_) | poll @ Poll::Pending => poll,
        }
    }
}

/// Request wrapper that invalidates [`CacheMe`]'s cached [`Me`] after a
/// successful bot-profile update (such as [`Requester::set_my_settings`] or
/// [`Requester::set_my_name`]).
#[must_use = "Requests are lazy and do nothing unless sent"]
pub struct ClearMeRequest<R: Request>(R, Arc<RwLock<CacheState>>);

impl<R> Request for ClearMeRequest<R>
where
    R: Request,
{
    type Err = R::Err;
    type Send = ClearMeSend<R>;
    type SendRef = ClearMeSendRef<R>;

    fn send(self) -> Self::Send {
        ClearMeSend(ClearOnOk(self.0.send(), self.1))
    }

    fn send_ref(&self) -> Self::SendRef {
        ClearMeSendRef(ClearOnOk(self.0.send_ref(), Arc::clone(&self.1)))
    }
}

impl<R: Request> HasPayload for ClearMeRequest<R> {
    type Payload = R::Payload;

    fn payload_mut(&mut self) -> &mut Self::Payload {
        self.0.payload_mut()
    }

    fn payload_ref(&self) -> &Self::Payload {
        self.0.payload_ref()
    }
}

impl<R: Request> IntoFuture for ClearMeRequest<R> {
    type Output = Result<Output<R>, R::Err>;
    type IntoFuture = ClearMeSend<R>;

    fn into_future(self) -> Self::IntoFuture {
        self.send()
    }
}

#[pin_project::pin_project]
pub struct ClearMeSend<R: Request>(#[pin] ClearOnOk<R::Send>);

impl<R: Request> Future for ClearMeSend<R> {
    type Output = Result<Output<R>, R::Err>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.project().0.poll(cx)
    }
}

#[pin_project::pin_project]
pub struct ClearMeSendRef<R: Request>(#[pin] ClearOnOk<R::SendRef>);

impl<R: Request> Future for ClearMeSendRef<R> {
    type Output = Result<Output<R>, R::Err>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.project().0.poll(cx)
    }
}

#[pin_project::pin_project]
struct ClearOnOk<F>(#[pin] F, Arc<RwLock<CacheState>>);

impl<F: Future<Output = Result<T, E>>, T, E> Future for ClearOnOk<F> {
    type Output = Result<T, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        match this.0.poll(cx) {
            Poll::Ready(Ok(ok)) => {
                let mut state = this.1.write().unwrap_or_else(|e| e.into_inner());
                state.epoch = state.epoch.wrapping_add(1);
                state.me = None;
                Poll::Ready(Ok(ok))
            }
            poll @ Poll::Ready(_) | poll @ Poll::Pending => poll,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        sync::mpsc,
    };

    use futures::channel::oneshot;

    use super::*;
    use crate::{
        payloads::{SetMyNameSetters, SetMySettingsSetters},
        Bot,
    };

    fn read_http_request(stream: &mut TcpStream) -> String {
        let mut buf = [0_u8; 4096];
        let mut filled = Vec::new();
        loop {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            filled.extend_from_slice(&buf[..n]);
            if let Some(pos) = filled.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&filled[..pos]);
                let len = headers
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                if filled.len() >= pos + 4 + len {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&filled).lines().next().unwrap_or_default().to_owned()
    }

    fn write_json_response(stream: &mut TcpStream, body: &str) {
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: \
             {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(reply.as_bytes()).unwrap();
        stream.flush().unwrap();
    }

    #[tokio::test]
    async fn set_my_settings_invalidates_cached_me() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let responses = [
                r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"Bot","username":"TestBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
                r#"{"ok":true,"result":true}"#,
                r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"Bot","username":"TestBot","can_join_groups":false,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
            ];
            for body in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = read_http_request(&mut stream);
                write_json_response(&mut stream, body);
            }
        });

        let api_url = reqwest::Url::parse(&format!("http://{addr}")).unwrap();
        let cached = CacheMe::new(Bot::new("test-token").set_api_url(api_url));
        let cloned = cached.clone();

        let initial = cached.get_me().await.unwrap();
        assert!(initial.can_join_groups);
        // Served from cache without hitting the mock server.
        assert!(cloned.get_me().await.unwrap().can_join_groups);

        cached.set_my_settings().can_join_groups(false).await.unwrap();

        let refreshed = cloned.get_me().await.unwrap();
        assert!(!refreshed.can_join_groups);

        server.join().unwrap();
    }

    #[tokio::test]
    async fn set_my_name_invalidates_cached_me() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let steps = [
                (
                    "POST /bottest-token/GetMe ",
                    r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"OldBot","username":"TestBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
                ),
                ("POST /bottest-token/SetMyName ", r#"{"ok":true,"result":true}"#),
                (
                    "POST /bottest-token/GetMe ",
                    r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"NewBot","username":"TestBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
                ),
            ];
            for (expected_prefix, body) in steps {
                let (mut stream, _) = listener.accept().unwrap();
                let req_line = read_http_request(&mut stream);
                assert!(req_line.starts_with(expected_prefix), "unexpected request: {req_line}");
                write_json_response(&mut stream, body);
            }
        });

        let api_url = reqwest::Url::parse(&format!("http://{addr}")).unwrap();
        let cached = CacheMe::new(Bot::new("test-token").set_api_url(api_url));
        let cloned = cached.clone();

        let initial = cached.get_me().await.unwrap();
        assert_eq!(initial.first_name, "OldBot");
        // Served from cache without hitting the mock server.
        assert_eq!(cloned.get_me().await.unwrap().first_name, "OldBot");

        cached.set_my_name().name("NewBot").await.unwrap();

        let refreshed = cloned.get_me().await.unwrap();
        assert_eq!(refreshed.first_name, "NewBot");

        server.join().unwrap();
    }

    #[tokio::test]
    async fn concurrent_in_flight_get_me_does_not_overwrite_invalidation() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let (get_me_started_tx, get_me_started_rx) = oneshot::channel::<()>();
        let (release_stale_tx, release_stale_rx) = mpsc::channel::<()>();

        let server = std::thread::spawn(move || {
            // 1. Accept initial `GetMe` and hold its response until invalidation finishes.
            let (mut stale_stream, _) = listener.accept().unwrap();
            let req1 = read_http_request(&mut stale_stream);
            assert!(req1.starts_with("POST /bottest-token/GetMe "), "unexpected req1: {req1}");
            get_me_started_tx.send(()).unwrap();

            let stale_responder = std::thread::spawn(move || {
                release_stale_rx.recv().unwrap();
                write_json_response(
                    &mut stale_stream,
                    r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"Bot","username":"TestBot","can_join_groups":true,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
                );
            });

            // 2. Accept and immediately complete `SetMySettings`.
            let (mut settings_stream, _) = listener.accept().unwrap();
            let req2 = read_http_request(&mut settings_stream);
            assert!(
                req2.starts_with("POST /bottest-token/SetMySettings "),
                "unexpected req2: {req2}"
            );
            write_json_response(&mut settings_stream, r#"{"ok":true,"result":true}"#);
            drop(settings_stream);

            stale_responder.join().unwrap();

            // 3. Subsequent `GetMe` must hit the server because the stale response was
            //    ignored.
            let (mut fresh_stream, _) = listener.accept().unwrap();
            let req3 = read_http_request(&mut fresh_stream);
            assert!(req3.starts_with("POST /bottest-token/GetMe "), "unexpected req3: {req3}");
            write_json_response(
                &mut fresh_stream,
                r#"{"ok":true,"result":{"id":42,"is_bot":true,"first_name":"Bot","username":"TestBot","can_join_groups":false,"can_read_all_group_messages":false,"supports_inline_queries":false,"has_main_web_app":false}}"#,
            );
        });

        let api_url = reqwest::Url::parse(&format!("http://{addr}")).unwrap();
        let cached = CacheMe::new(Bot::new("test-token").set_api_url(api_url));
        let cloned = cached.clone();

        // Start an in-flight `get_me` while the cache is empty.
        let in_flight = tokio::spawn(async move { cached.get_me().await.unwrap() });

        // Wait until the server has received the initial `GetMe` request.
        get_me_started_rx.await.unwrap();

        // Complete an invalidation while the initial `GetMe` is still in flight.
        cloned.set_my_settings().can_join_groups(false).await.unwrap();

        // Release the stale `GetMe` response and await the in-flight task.
        release_stale_tx.send(()).unwrap();
        let stale = in_flight.await.unwrap();
        assert!(stale.can_join_groups);

        // Cache must still be empty, so the next `get_me()` fetches fresh data.
        let fresh = cloned.get_me().await.unwrap();
        assert!(!fresh.can_join_groups);

        server.join().unwrap();
    }
}
