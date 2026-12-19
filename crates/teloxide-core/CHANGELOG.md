# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## unreleased

### Fixed

- Omit the response body and parser message from `RequestError::InvalidJson` debug and display output. `Error::source()` now returns `None` for this variant. Match the original `raw` and `source` fields for explicit inspection (#29).

## 0.25.0 - 2026-12-04

### Added

- Add `RichMessage::project_rich_texts()` for multi-block `TextQuote::rich_texts` projection
- Add `show_caption_above_media` to `EditMessageCaptionInline` and `live_period` to `EditMessageLiveLocationInline` [**BC**]

### Changed

- Generalize `ClearMeRequest<R>` over any `R: Request` and wire `CacheMe::set_my_name` through it to invalidate cached `Me` on success [**BC**]

### Fixed

- Update `TextQuote::project_rich_texts()` to separate quoted rich blocks with `\n` per Bot API 10.4+, avoid duplicating Bot API 10.5 `expandable_blockquote` `text`+`blocks`, and skip invisible/spanned cells in `RichMessage::project()` tables while keeping visible empty cells
- Omit `RichBlockListItemType::Unknown` and serialize valid default alignments for `RichBlockTableCellAlign::Unknown` / `RichBlockTableCellValign::Unknown` instead of invalid wire literals
- Guard `CacheMe` with a generation epoch so an in-flight `get_me()` cannot overwrite a concurrent invalidation from `set_my_settings()` or `set_my_name()`
- Trim leading `@` on primary `Me::user.username` in `Me::all_usernames()`, include `guard_bot` in `ChatFullInfo::mentioned_users()`, and return `None` from `Message::{url, comment_url, url_in_thread}` for ephemeral messages
- Make `MediaLivePhoto::deserialize` tolerate malformed sibling `photo` without failing the message and avoid unnecessary allocations when `live_photo.photo` is already present
- Guard `DefaultParseMode` on `SendPoll`, `EditMessageCaption`, `EditMessageCaptionInline`, `EditEphemeralMessageCaption`, `SendLivePhoto`, `SendChecklist`, and `EditMessageChecklist` against omitted/empty text and explicit entities
- Use ASCII case-insensitive scheme checks in `InputFile::deserialize` and wrap `Bot::execute_multipart` / `execute_multipart_ref` in `stacker::maybe_grow`
- Move `MediaKind::Text` immediately after `MediaKind::RichMessage` and refactor `ExternalReplyInfo::deserialize` to stream header fields directly without full-object `Value` buffering while keeping key-order-independent precedence

## 0.24.0 - 2026-11-29

### Added

- Support for Telegram Bot API 10.5: [**BC**]
  - Export `pub type BotFullInfo = Me;`, derive `JsonSchema` on `Me`, add `active_usernames`, `inline_query_placeholder`, `needs_inline_query_location`, and `has_topic_sidebar` to `Me`, and add `Me::all_usernames()` and `Me::bot_invite_url()`
  - Add `CallbackQueryMode` (`Default`, `Auto`, `Inline`) and `set_my_settings` (wired across `Bot`, `Requester`, `CacheMe` with automatic cache invalidation on success, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`)
  - Add `WriteAccessAllowed::inviter` and chain it into `Message::mentioned_users()`
  - Update `CallbackQuery` docs for `SetMySettings::callback_query_mode`

### Changed

- Align `custom_v2.json` and `schema.ron` with Bot API 10.5 (`getMe` returning `BotFullInfo`, removing the 10 bot-only fields from `User` and cleaning up the `User` field exceptions in `rust_types_check_codegen.rs`)

## 0.23.0 - 2026-11-28

### Added

- Support for Telegram Bot API 10.4: [**BC**]
  - Add HTML Widgets & widget queries (`WidgetId`, `WidgetQueryId`, `Widget`, `WidgetQuery`, `SharedWidgetQuery`, `WidgetQueryType`, `WidgetQueryTypeData`, `WidgetQueryTypeSignData`, `WidgetQueryTypeSentTransaction`, `WidgetQueryWallet`, `InputWidgetMessageContent`, `InputSharedWidgetMessageContent`, `InputMessageContent::{Widget, SharedWidget}`, `MediaWidget` / `MediaKind::Widget`, `ExternalReplyInfoKind::Widget`, `UpdateKind::{WidgetQuery, SharedWidgetQuery}`, `AllowedUpdate::{WidgetQuery, SharedWidgetQuery}`) and methods `send_widget`, `send_shared_widget`, `answer_widget_query`, `edit_message_widget_data`, `edit_message_widget_data_inline`, and `edit_shared_widget_data` (wired across `Requester`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`)
  - Add TON wallet & NFT types (`TonNftAttribute`, `TonNft`, `TonWalletCardSticker`, `TonWalletCard`, `TonWalletTransfer`, `ChatFullInfoPrivate::ton_wallet_card`, `ChatFullInfo::ton_wallet_card()`, `MessageTonWalletTransfer`, `MessageKind::TonWalletTransfer`, `Message::ton_wallet_transfer()`)
  - Add chat share themes (`EmojiType*`, `ChatShareTheme*`, `ChatShareThemeBackdrop`, `ChatShareThemeBackdrops`, `ChatFullInfo::share_theme`, and `get_chat_share_theme_backdrops`)
  - Add `get_unique_gift`, `delete_business_account_gift`, and `PaidMessagesWaived` (`MessagePaidMessagesWaived`, `MessageKind::PaidMessagesWaived`, `Message::paid_messages_waived()`)
  - Add `RichTextTonAddress` (`RichTextFormatted::TonAddress`), `Eq`/`Hash` across `RichText*` and `RichMessageButton*`, `TextQuote::rich_texts_typed()`, `ReplyParameters::quote_rich_texts` (omitting `quote`, `quote_parse_mode`, and `quote_entities` on the wire when non-empty), `Message::bot_topic_url()` / `Message::bot_topic_url_of()`, schema-checked `MessageEntityKind::{BankCardNumber, TonAddress}`, and `custom_description_parse_mode` / `custom_description_entities` on `verify_user` / `verify_chat`

### Changed

- Rename `StoryAreaPosition` to `AreaPosition` [**BC**]
- Record `chat_id` as server-optional for the 14 ephemeral-capable send methods in `custom_v2.json` while keeping `chat_id: Recipient` required on Rust constructors and documenting placeholder `ChatId` usage on `EphemeralMessageParameters::for_callback`

## 0.22.0 - 2026-11-28

### Added

- Support for Telegram Bot API 10.3: [**BC**]
  - Add `RichMessageButton`, `RichMessageButtonKind`, `RichMessageButtonStyle` (including `Link`), `RichTextButton` (`RichTextFormatted::Button`), `RichBlockButtonsAlign`, `RichBlock{Buttons, ExpandableBlockQuotation, Document}`, `InputRichBlock{Buttons, ExpandableBlockQuotation, Document}`, and `is_compact` on `RichBlockTable` / `InputRichBlockTable`
  - Add `ephemeral_message_parameters` to `send_rich_message` and the 12 additional single-message send methods (`send_photo`, `send_live_photo`, `send_audio`, `send_document`, `send_video`, `send_animation`, `send_voice`, `send_video_note`, `send_location`, `send_venue`, `send_contact`, `send_sticker`) and share the callback-only `Throttle` bypass logic across all 14 methods
  - Add `edit_ephemeral_message_caption::show_caption_above_media`, `can_stop` / `keep_on_stop` on `send_message_draft` / `send_rich_message_draft`, and `promote_chat_member::can_send_welcome_messages`
  - Add `MessageGenerationStopped`, `UpdateKind::StoppedMessageGeneration`, `AllowedUpdate::StoppedMessageGeneration`, `CommunityChatJoined`, `MessageKind::CommunityChatJoined`, `ChatAdministratorRights::can_send_welcome_messages`, `Administrator::can_send_welcome_messages` / `ChatMemberKind::can_send_welcome_messages()`, `force_reply` on `InlineKeyboardMarkup` & `KeyboardMarkup`, `text` / `entities` / `is_private` on `UniqueGiftInfo`, and `DisabledButton` schema checking on `InlineKeyboardButtonKind`

### Changed

- Make `EditEphemeralMessageText::text` optional, add `EditEphemeralMessageText::rich_message`, drop `Eq`/`Hash` on `EditEphemeralMessageText`, and switch `Bot::EditEphemeralMessageText` from `JsonRequest` to `MultipartRequest` (removing positional `text` from `Requester::edit_ephemeral_message_text` / `ErasedRequester::edit_ephemeral_message_text` and skipping `DefaultParseMode` when `rich_message` is set) [**BC**]

## 0.21.0 - 2026-11-28

### Added

- Support for Telegram Bot API 10.2: [**BC**]
  - Add `InputRichBlock` (21 tagged variants and block structs), `InputRichBlockListItem`, `InputRichMessageMedia`, `InputRichMessageMediaKind`, `InputMediaVoiceNote`, and `blocks` / `media` fields + `PartialEq`/`Deserialize` support on `InputRichMessage` and `InputMedia*` (`InputFile` gains `PartialEq` and `Deserialize`)
  - Add `edit_ephemeral_message_text`, `edit_ephemeral_message_media` (`MultipartRequest`), and `edit_ephemeral_message_caption` across `Bot`, `Requester`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`
  - Add `ReplyParameters::ephemeral_message_id` / `ReplyParameters::ephemeral(...)` and `BotCommand::is_ephemeral`
  - Add `CommunityId`, `Community`, `CommunityChatAdded`, `CommunityChatRemoved`, `ChatFullInfo::community`, and `MessageKind::{CommunityChatAdded, CommunityChatRemoved}` (`Message::community_chat_added()` / `community_chat_removed()`)
  - Add `BotSubscriptionState`, `BotSubscriptionUpdated`, `UpdateKind::Subscription`, and `AllowedUpdate::Subscription`

### Changed

- Switch `Bot::SendRichMessage` and `Bot::EditMessageText` from `JsonRequest` to `MultipartRequest` (with `MultipartPayload` implementations) so `InputRichMessageMedia` attachments upload via multipart [**BC**]
- Make `ReplyParameters::message_id` optional (`Option<MessageId>`) alongside `ephemeral_message_id: Option<EphemeralMessageId>` [**BC**]
- Drop `Eq` and `Hash` derives from `InputRichMessage` and `InputRichMessageContent` [**BC**]

## 0.20.0 - 2026-11-28

### Added

- Support for Telegram Bot API 10.1: [**BC**]
  - Split `types::rich_message` into `mod.rs`, `text.rs`, `blocks.rs`, and `input.rs`; add `RichText`, `RichTextFormatted`, all 25 `RichText*` nodes, `RichBlock`, all 21 `RichBlock*` nodes, `RichBlockCaption`, `RichBlockTableCell*`, `RichBlockListItem*`, `RichMessage::blocks_typed()`, `InputRichMessage`, and `InputRichMessageContent` (`InputMessageContent::RichMessage`) while preserving `RichMessage::blocks: Vec<serde_json::Value>` and `RichMessage::project()`
  - Add `send_rich_message` (throttled), `send_rich_message_draft` (unthrottled), `answer_chat_join_request_query`, and `send_chat_join_request_web_app` across `Bot`, `Requester`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`
  - Add `rich_message` to `EditMessageText` and `EditMessageTextInline` and make `text` optional on both (updating `VisitParseModes` so `DefaultParseMode` does not inject `parse_mode` when `rich_message` is set); add `link_preview_options` to `EditMessageTextInline`
  - Add `ChatJoinRequestQueryId`, `ChatJoinRequestQueryResult`, `ChatJoinRequest::query_id`, `ChatFullInfo::guard_bot`, and `Me::supports_join_request_queries`
  - Add `Link`, `InputMediaLink`, `PollMedia::link`, and `InputPollOptionMedia::Link`

### Changed

- Make `SendMessageDraft::text` optional (`SendMessageDraftSetters::text` instead of required constructor arg, skipping `DefaultParseMode` when omitted) [**BC**]
- Widen `SendGame::chat_id`, `SendChecklist::chat_id`, and `EditMessageChecklist::chat_id` from `ChatId` to `Recipient` across `Requester`, `Bot`, and `ErasedRequester` [**BC**]

## 0.19.2 - 2026-11-28

### Added

- Add `Me::try_mention()` and `Me::try_tme_url()` non-panicking helpers for bots without a main username

### Fixed

- Add `#[serde(default, ...)]` on optional `mime_type` fields in `Animation`, `Video`, `Audio`, and `Voice`, and on optional `SuggestedPostInfo::send_date`, so payloads omitting them deserialize cleanly
- Populate `MediaLivePhoto.live_photo.photo` and `ExternalReplyInfoKind::LivePhoto` `.photo` from top-level/sibling `photo` when the nested `live_photo.photo` field is omitted
- Restore derived single-pass `Message` deserialization with a streaming `MessageKind` empty-fallback visitor (preserving `message_id`/`chat_id` context, distinguishing failed modelled content from unrecognized keys, and logging known unmodelled 10.1–10.5 keys at `debug`), and switch `MessageEntityKind` (with safe out-of-order field buffering) and `InlineKeyboardButtonKind` to single-pass streaming `MapAccess` deserializers
- Skip serializing `None | Some(ButtonStyle::Unknown)` on `InlineKeyboardButton::style` and `KeyboardButton::style` while keeping `InlineKeyboardButtonKind::Unknown` store-and-reload roundtrippable
- Fail closed (`false`) in `ChatMemberKind::can_manage_tags()` when `Administrator::can_manage_tags` is omitted
- Fix `Poll::members_only` / `SendPoll::members_only` documentation and schema descriptions (`users who have been members of the chat for more than 24 hours`)

## 0.19.1 - 2026-11-27

### Added

- Add `MessageEntityKind::{BankCardNumber, TonAddress, Unknown { kind: String }}` (plus `MessageEntity::{bank_card_number, ton_address}`), `DisabledButton` + `InlineKeyboardButtonKind::{Disabled, Unknown}` (plus `InlineKeyboardButton::disabled`), and `#[serde(other)] Unknown` on `ButtonStyle`, `UniqueGiftOrigin`, and `UniqueGiftModelRarity` so future Telegram entity/button/style values do not collapse messages into `MessageKind::Empty {}` [**BC**]
- Implement `InputFileLike` for `InputStoryContent` and mark `PostStory` / `EditStory` `@[multipart = content]`
- Add `Me::try_username()`, `RichMessage::project_inline()`, and `TextQuote::project_rich_texts()`

### Changed

- Switch `Bot::PostStory`, `Bot::EditStory`, and `Bot::ReplaceStickerInSet` from `JsonRequest` to `MultipartRequest` so uploaded files are attached in `multipart/form-data` instead of dangling `attach://` strings [**BC**]
- Include `LivePhoto::photo` in `Message::photo()` so photo consumers match live photos carrying still sizes while `Message::live_photo()` stays distinct
- Forward `Throttle::send_message_draft` unthrottled so 30-second draft previews bypass per-chat message queueing

### Fixed

- Log a warning in `Message` deserialization when falling back to `MessageKind::Empty {}` while unparsed content keys remain, pointing reports to `https://github.com/sailself/teloxidium/issues`
- Resolve omitted `ChatPermissionsRaw::can_edit_tag` and `ChatMemberKind::can_manage_tags()` from `can_pin_messages` on read; align `ExternalReplyInfo` map deserialization to parse only the winning content key so malformed lower-priority duplicates do not fail decoding
- Decode `UpdateKind` map keys using `Cow<'de, str>` so `serde_json::from_value` and `serde_json::from_reader` succeed identically to `from_str`
- Return a deserialization error instead of panicking in `PollAnswer` when both `user` and `voter_chat` are absent
- Redact error bodies for `GetManagedBotToken` and `ReplaceManagedBotToken` under `Trace` (`TRACE_RESPONSES_VERBOSE`)
- Align `custom_v2.json` (`sendMediaGroup` + `InputMediaLivePhoto`, `sendLivePhoto` `InputFile | String`, required `Poll::members_only`, `sendPoll.maybe_multipart`), enforce `maybe_multipart` vs `MultipartRequest` parity in `ron_check`, and fix minor Bot API doc strings (`guest_*`, `ManagedBotUpdated`, `Poll`, `KeyboardButtonRequestManagedBot`, `sendGift*`)

## 0.19.0 - 2026-11-27

### Added

- Support for TBA 10.0 (May 8, 2026)
  - **Guest Mode:** Add `GuestQueryId`, `SentGuestMessage`, `Me::supports_guest_queries`, `Message::{guest_bot_caller_user, guest_bot_caller_chat, guest_query_id}` (+ `Message::guest_bot_caller_user()` / `guest_bot_caller_chat()` / `mentioned_users()`), `UpdateKind::GuestMessage`, `AllowedUpdate::GuestMessage`, and `Requester::answer_guest_query` (`VisitParseModes`) [**BC**]
  - **Live Photos:** Add `LivePhoto`, `InputMediaLivePhoto` (`InputMedia::LivePhoto`), `PaidMediaLivePhoto` (`PaidMedia::LivePhoto`), `InputPaidMediaLivePhoto` (`InputPaidMedia::LivePhoto`), `MediaLivePhoto` (`MediaKind::LivePhoto` before `MediaKind::Photo`), `ExternalReplyInfoKind::LivePhoto` (before `Photo`), `Message::live_photo()` + caption/spoiler/above-media/media-group getters, and `Requester::send_live_photo` (`MultipartRequest`, `VisitParseModes`, throttled); support dual-file extraction in `InputMedia::files`/`files_mut` (plus `Video::cover`) and `InputPaidMedia::files`/`files_mut` [**BC**]
  - **Polls:** Add `PollMedia`, `InputPollMedia`, `InputPollOptionMedia`, `InputMediaSticker`, `InputMediaLocation`, `InputMediaVenue`, `Poll::{media, explanation_media, members_only, country_codes}` (always serializing `members_only`), `PollOption::media`, `InputPollOption::media` (`InputPollOptionFormatting` retains `Deserialize`), and `SendPoll::{media, explanation_media, members_only, country_codes}` (`1-12` options); drop `Eq`/`Hash` from `Poll` and `PollOption`, `PartialEq`/`Eq`/`Hash` from `SendPoll`, and `PartialEq`/`Eq`/`Hash`/`Deserialize` from `InputPollOption` [**BC**]
  - **Chat Management:** Add `ChatPermissions::REACT_TO_MESSAGES` (`1 << 15`, `can_react_to_messages()`, defaulting omitted JSON values from `can_send_messages` while always serializing in `ChatPermissionsRaw`), `Restricted::can_react_to_messages`, `GetChatAdministrators::return_bots`, `Requester::delete_all_message_reactions`, and `Requester::delete_message_reaction` [**BC**]
  - **Managed Bots & General:** Add `BotAccessSettings`, `Requester::get_managed_bot_access_settings`, `Requester::set_managed_bot_access_settings`, and `Requester::get_user_personal_chat_messages`; update `SendMessageDraft::text` docs for empty `0-4096` character placeholder drafts [**BC**]

### Changed

- Switch `Bot::SendPoll` from `JsonRequest<payloads::SendPoll>` to `MultipartRequest<payloads::SendPoll>` (`SendPoll` now implements `MultipartPayload`) and update `DefaultParseMode` (`VisitParseModes`) to guard `SendLivePhoto`/`InputMedia::LivePhoto` on `caption_entities.is_none()` and handle `InlineQueryResult::input_message_content` replacement text + `entities`/`caption_entities` [**BC**]

## 0.18.0 - 2026-11-27

### Added

- Support for TBA 9.6 (April 3, 2026)
  - Add Managed Bots types (`KeyboardButtonRequestManagedBot`, `ManagedBotCreated`, `ManagedBotUpdated`, `PreparedKeyboardButton`), `ButtonRequest::RequestManagedBot`, `Me::can_manage_bots`, `MessageKind::ManagedBotCreated`, `UpdateKind::ManagedBot`, and `AllowedUpdate::ManagedBot` [**BC**]
  - Add `get_managed_bot_token`, `replace_managed_bot_token`, and `save_prepared_keyboard_button` methods to `Requester` (also implemented on `Bot`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`, with `Trace` redacting token payloads under `TRACE_RESPONSES_VERBOSE`) [**BC**]
  - Validate mutually exclusive request fields when deserializing `KeyboardButton` directly
  - Overhaul Polls for TBA 9.6: replace `Poll::correct_option_id` and `SendPoll::correct_option_id` with `correct_option_ids` (while deserializing legacy `correct_option_id` and deriving omitted `allows_revoting` from `poll_type`), widen `SendPoll::open_period` to `u32` (max `2628000`), add `Poll::{allows_revoting, description, description_entities}`, `PollOption::{persistent_id, added_by_user, added_by_chat, addition_date}`, `PollAnswer::option_persistent_ids`, `ReplyParameters::poll_option_id`, `MessageCommon::reply_to_poll_option_id`, `PollOptionAdded`/`PollOptionDeleted` (`MessageKind` + `Message::mentioned_users`), and `SendPoll::{allows_revoting, shuffle_options, allow_adding_options, hide_results_until_closes, description, description_parse_mode, description_entities}` [**BC**]
  - Update `DefaultParseMode` on `SendPoll` to populate both `explanation_parse_mode` and `description_parse_mode` when their corresponding entity lists are absent
  - Update documentation to note `date_time` entity support in `TextQuote::entities`, `ReplyParameters::quote`, `InputChecklist::title_entities`, `InputChecklistTask::text_entities`, `SendGift`/`SendGiftChat`, and `GiftPremiumSubscription`

## 0.17.0 - 2026-11-27

### Added

- Support for TBA 9.5 (March 1, 2026)
  - Add `set_chat_member_tag` method to `Requester` (also implemented on `Bot`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`) [**BC**]
  - Add `tag` field to `Member` and `Restricted`, `can_edit_tag` field to `Restricted`, `can_manage_tags: Option<bool>` field to `Administrator`, and `ChatMemberKind::{tag, can_manage_tags}` getters [**BC**]
  - Add `can_manage_tags: Option<bool>` and make `can_manage_direct_messages` optional (`Option<bool>`) on `ChatAdministratorRights` [**BC**]
  - Add `ChatPermissions::EDIT_TAG` (`1 << 14`) bitflag and `ChatPermissions::can_edit_tag()` helper, plus `can_edit_tag` serialization in `ChatPermissionsRaw`
  - Add `sender_tag` field to `Message` [**BC**]
  - Add `can_manage_tags` parameter to `promote_chat_member` (`PromoteChatMember::can_manage_tags`) [**BC**]
  - Complete Bot API 9.5 schema alignment (`date_time` entity docs in `ParseMode`, `send_message_draft` docs reflecting availability to all bots in private chats)

## 0.16.0 - 2026-11-27

### Added

- Support for TBA 9.4 (February 9, 2026)
  - Add `ButtonStyle`, `ChatOwnerLeft`, `ChatOwnerChanged`, `VideoQuality`, `UserProfileAudios`, and `UniqueGiftModelRarity` types
  - Add `get_user_profile_audios`, `set_my_profile_photo` (`MultipartRequest`), and `remove_my_profile_photo` methods to `Requester` (also implemented on `Bot`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`) [**BC**]
  - Add `icon_custom_emoji_id` and `style` fields and builder methods to `KeyboardButton` and `InlineKeyboardButton` [**BC**]
  - Add `allows_users_to_create_topics` field to `Me` struct [**BC**]
  - Add `qualities` field to `Video` struct [**BC**]
  - Add `first_profile_audio` field to `ChatFullInfoPrivate` and `ChatFullInfo::first_profile_audio()` getter [**BC**]
  - Add `is_burned` field to `UniqueGift` and `rarity` field to `UniqueGiftModel` [**BC**]
  - Add `chat_owner_left` and `chat_owner_changed` service messages (`MessageKind::{ChatOwnerLeft, ChatOwnerChanged}`, `MessageChatOwnerLeft`, `MessageChatOwnerChanged`, and `Message::{chat_owner_left, chat_owner_changed}`) [**BC**]
  - Update `create_forum_topic` documentation for private-chat forum topics

### Changed

- Support `InputFile` uploads in `set_business_account_profile_photo` and `set_my_profile_photo`:
  - Implement `InputFileLike` for `InputProfilePhoto` and `SerializeMap` on `serde_multipart`'s `PartSerializer`.
  - Switch `Bot::SetBusinessAccountProfilePhoto` from `JsonRequest` to `MultipartRequest` (`SetBusinessAccountProfilePhoto` now implements `MultipartPayload`) [**BC**]

## 0.15.0 - 2026-11-26

### Added

- Support for TBA 9.3 (December 31, 2025)
  - Add `DraftId`, `GiftBackground`, `UniqueGiftColors`, and `UserRating` structs
  - Add `send_message_draft` (`VisitParseModes`, throttled), `get_user_gifts`, `get_chat_gifts`, and `repost_story` methods to `Requester` (also implemented on `Bot`, `CacheMe`, `Trace`, `ErasedRequester`, `DefaultParseMode`, and `Throttle`) [**BC**]
  - Add `has_topics_enabled` field to `Me` struct [**BC**]
  - Add `is_name_implicit` field to `ForumTopic` and `ForumTopicCreated` structs [**BC**]
  - Add `gifts_from_channels` field to `AcceptedGiftTypes` struct [**BC**]
  - Add `is_premium`, `has_colors`, `personal_total_count`, `personal_remaining_count`, `background`, and `unique_gift_variant_count` fields to `Gift` struct [**BC**]
  - Add `gift_id`, `is_premium`, `is_from_blockchain`, and `colors` fields to `UniqueGift` struct [**BC**]
  - Add `is_upgrade_separate` and `unique_gift_number` fields to `GiftInfo` and `OwnedGiftRegular` structs [**BC**]
  - Add `GiftedUpgrade` and `Offer` variants to `UniqueGiftOrigin` enum [**BC**]
  - Add `completed_by_chat` field to `ChecklistTask` struct [**BC**]
  - Add `unique_gift_colors` and `paid_message_star_count` fields to `ChatFullInfo`, `rating` field to `ChatFullInfoPrivate`, and `ChatFullInfo::rating()` getter [**BC**]
  - Add `gift_upgrade_sent` service message (`MessageKind::GiftUpgradeSent`, `MessageGiftUpgradeSent`, and `Message::gift_upgrade_sent()`) [**BC**]
  - Add `exclude_from_blockchain` parameter to `get_business_account_gifts` method
  - Add `message_effect_id` parameter to `forward_message` and `copy_message` methods
  - Update docs for private-chat forum topics (`Message::thread_id`, `Message::is_topic_message`), Fragment usernames (`Me::username`), and increased `send_paid_media` limit (`1-25000` Telegram Stars)

### Changed

- Support for TBA 9.3 (December 31, 2025)
  - Replaced `last_resale_star_count` field in `UniqueGiftInfo` with `last_resale_currency: Option<String>` and `last_resale_amount: Option<u64>` [**BC**]
  - Replaced `exclude_limited` parameter in `get_business_account_gifts` with `exclude_limited_upgradable` and `exclude_limited_non_upgradable` [**BC**]

## 0.14.0 - 2026-11-26

### Added

- Add `MessageEntityKind::DateTime` and `MessageEntity::date_time` for
  Bot API 9.5+ `date_time` message entities. [**BC**]
- Receive rich Telegram messages through the standard update API. Use
  `Message::rich_message()` to access the original blocks and
  `RichMessage::project()` for readable text, link entities, username
  mentions, and ordered file references. `MediaKind::RichMessage` extends the
  public enum, and `TextQuote::rich_texts` retains the original rich quote
  fragments. [**BC**]
- Send ephemeral text messages with `SendMessage::ephemeral_message_parameters`.
  Use the returned `Message::ephemeral_message_id` with
  `edit_ephemeral_message_reply_markup` or `delete_ephemeral_message`. These
  APIs add fields to `Message` and methods to `Requester`. [**BC**]

- Support for TBA 9.2 ([#1403](https://github.com/teloxide/teloxide/pull/1403))
  - Add `checklist_task_id` field to `ReplyParameters` struct
  - Add `reply_to_checklist_task_id` field to `Message` struct
  - Add `publisher_chat` field to `Gift` and `UniqueGift` structs
  - Add `is_direct_messages` field to `PublicChatSupergroup` and `ChatFullInfoPublicSupergroup` structs
  - Add `parent_chat` field to `ChatFullInfoPublicSupergroup` struct
  - Add `DirectMessagesTopic` and `TopicId` structs, and added field `direct_messages_topic` to `Message` struct
  - Add `direct_messages_topic_id` parameter to `send_message`, `send_photo`, `send_video`, `send_animation`, `send_audio`, `send_document`, `send_paid_media`, `send_sticker`, `send_video_note`, `send_voice`, `send_location`, `send_venue`, `send_contact`, `send_dice`, `send_invoice`, `send_media_group`, `copy_message`, `copy_messages`, `forward_message` and `forward_messages` methods
  - Add `SuggestedPostParameters` struct and `suggested_post_parameters` parameter to `send_message`, `send_photo`, `send_video`, `send_animation`, `send_audio`, `send_document`, `send_paid_media`, `send_sticker`, `send_video_note`, `send_voice`, `send_location`, `send_venue`, `send_contact`, `send_dice`, `send_invoice`, `copy_message` and `forward_message` methods
  - Add `message_thread_id` parameter to `send_paid_media` method
  - Add `approve_suggested_post` and `decline_suggested_post` methods
  - Add `can_manage_direct_messages` field to `Administrator` and `ChatAdministratorRights` structs
  - Add `can_manage_direct_messages` parameter to `promote_chat_member` method
  - Add `is_paid_post` field to `Message` struct
  - Add `suggested_post_info` field to `Message` struct
  - Add `suggested_post_approved`, `suggested_post_approval_failed`, `suggested_post_declined`, `suggested_post_paid` and `suggested_post_refunded` service messages

### Changed

- `ExternalReplyInfo::kind` is optional. Replies with only origin metadata
  preserve the enclosing message. [**BC**]

- Support for TBA 9.2 ([#1403](https://github.com/teloxide/teloxide/pull/1403))
  - `ChatFullInfoPublicKind::Supergroup` is now of type `Box<ChatFullInfoPublicSupergroup>` instead of `ChatFullInfoPublicSupergroup` [**BC**]

### Fixed 

- Add local TBA file downloading support in `crate::net::download` ([#1173](https://github.com/teloxide/teloxide/pull/1173))

- Added schema and rust types checking ([#1396](https://github.com/teloxide/teloxide/pull/1396))
  - `delete_chat_photo` method now returns `True`, not `String`
  - `upload_sticker_file` method now returns `File` instead of `FileMeta`
  - `photo_size`, `photo_width` and `photo_height` parameters of `create_invoice_link` method now are of type `u32`, not `String`
  - `get_game_high_scores` method now returns `Vec<GameHighScore>`, not `True`
  - `BusinessMessagesDeleted` struct now has correct deserialization of `message_ids` field
  - `accent_color_id` field of `ChatFullInfo` struct now is of type `u8`, not `Option<u8>`
  - `EncryptedPassportElement` and `EncryptedPassportElementKind` structs now deserialize correctly
  - `photo` field of `PaidMediaPhoto` struct now is of type `Vec<PhotoSize>`, not `PhotoSize`
  - `premium_animation` field of `StickerKind::Regular` enum variant is now of type `Option<File>`, not `Option<FileMeta>`
  - `users` field of `VideoChatParticipantsInvited` struct now is of type `Vec<User>`, not `Option<Vec<User>>`

## 0.13.0 - 2025-07-11

### Added

- Support for TBA 8.1 ([#1377](https://github.com/teloxide/teloxide/pull/1377))
  - Add `nanostar_amount` field to `StarTransaction` struct
  - Add `AffiliateProgram` variant to `TransactionPartner` enum and `TransactionPartnerAffiliateProgram` struct
  - Add `AffiliateInfo` struct and `affiliate` field to `TransactionPartnerUser` struct

- Support for TBA 8.2 ([#1381](https://github.com/teloxide/teloxide/pull/1381))
  - Add `upgrade_star_count` field to `Gift` struct
  - Add `pay_for_upgrade` parameter to `send_gift` method
  - Removed `hide_url` field from `InlineQueryResultArticle` struct
  - Add `verify_user`, `verify_chat`, `remove_user_verification` and `remove_chat_verification` methods

- Support for TBA 8.3 ([#1383](https://github.com/teloxide/teloxide/pull/1383))
  - Add `send_gift_chat` method
  - Add `can_send_gift` field to `ChatFullInfo` struct
  - Add `TransactionPartner::Chat` enum variant and `TransactionPartnerChat` struct
  - Add `cover` and `start_timestamp` fields to `Video`, `InputMediaVideo` and `InputPaidMediaVideo` structs
  - Add `cover` and `start_timestamp` parameters to `send_video` method
  - Add `video_start_timestamp` parameter to `forward_message` and `copy_message` methods

- Support for TBA 9.0 ([#1385](pr1385) + [#1387](pr1387))
  - Add `paid_star_count` field to `MessageCommon` struct
  - Add `PaidMessagePriceChanged` service message
  - Add `premium_subscription_duration` field to `TransactionPartnerUser`
  - Add `gift_premium_subscription` method
  - Add `GiftInfo` and `UniqueGiftInfo` service messages
  - Add `AcceptedGiftTypes` struct
  - Add `UniqueGift`, `UniqueGiftModel`, `UniqueGiftSymbol`, `UniqueGiftBackdropColors`, and `UniqueGiftBackdrop` structs
  - Add `BusinessBotRights` struct
  - Add `read_business_message`, `delete_business_messages`, `set_business_account_name`, `set_business_account_username` and `set_business_account_bio` methods
  - Add `InputProfilePhotoStatic` and `InputProfilePhotoAnimated` structs and `InputProfilePhoto` enum
  - Add `set_business_account_profile_photo` and `remove_business_account_profile_photo` methods
  - Add `StarAmount` struct
  - Add `set_business_account_gift_settings`, `get_business_account_star_balance` and `transfer_business_account_stars` methods
  - Add `OwnedGift`, `OwnedGifts`, `OwnedGiftRegular` and `OwnedGiftUnique` structs
  - Add `get_business_account_gifts`, `convert_gift_to_stars`, `upgrade_gift` and `transfer_gift` methods
  - Add `InputStoryContentPhoto` and `InputStoryContentVideo` structs and `InputStoryContent` enum
  - Add `Argb` struct
  - Add `LocationAddress` and all `StoryArea*` structs
  - Add `post_story`, `edit_story` and `delete_story` methods

- Support for TBA 9.1 ([#1388](https://github.com/teloxide/teloxide/pull/1388))
  - Add `ChecklistTaskId`, `Checklist`, `ChecklistTask`, `InputChecklist`, and `InputChecklistTask` structs
  - Add `Checklist` to `MediaKind` and `ExternalReplyInfoKind` enums
  - Add `ChecklistTasksDone` and `ChecklistTasksAdded` service messages
  - Add `send_checklist` and `edit_message_checklist` methods
  - Increased the maximum number of options in a poll to 12
  - Add `get_my_star_balance` method
  - Add `DirectMessagePriceChanged` service message

### Changed

- Support for TBA 8.3 ([#1383](https://github.com/teloxide/teloxide/pull/1383))
  - `PaidMedia::Video` is now wrapped in a `Box`
  - `InputPaidMedia::Video` is now wrapped in a `Box`

- Support for TBA 9.0 ([#1385](pr1385) + [#1387](pr1387))
  - `TransactionPartnerUser` was reworked to have a `kind` field with `gift_purchase`, `invoice_payment`, `paid_media_payment`, `premium_purchase` getters
  - `can_send_gift` field in `ChatFullInfo` struct was replaced by `accepted_gift_types`
  - `can_reply` field in `BusinessConnection` struct was replaced by `rights`

### Fixed

- Fixed `create_forum_topic` to not require `icon_color` and `icon_custom_emoji_id` ([#1382](https://github.com/teloxide/teloxide/pull/1382))
- Fixed `send_gift` and `send_gift_chat` with `ParseMode` adaptor ([#1385](pr1385))

[pr1385]: https://github.com/teloxide/teloxide/pull/1385
[pr1387]: https://github.com/teloxide/teloxide/pull/1387

## 0.12.0 - 2025-06-19

### Added

- New id types ([#1153](https://github.com/teloxide/teloxide/pull/1153))
  - Add `PollId` struct
  - Add `CallbackQueryId` struct
  - Add `FileId` and `FileUniqueId` structs
  - Add `PreCheckoutQueryId` struct
  - Add `ShippingQueryId` struct
  - Add `InlineQueryId` struct
  - Add `BoostId` struct
  - Add `CustomEmojiId` struct
  - Add `MediaGroupId` struct
  - Add `EffectId` struct

- Support for TBA 7.6 ([#1356](pr1356))
  - Add `PaidMediaInfo`, `PaidMedia`, `PaidMediaPreview`, `PaidMediaPhoto` and `PaidMediaVideo` structs
  - Add `InputPaidMedia`, `InputPaidMediaPhoto` and `InputPaidMediaVideo` structs
  - Add `sendPaidMedia` TBA method
  - Add `can_send_paid_media` field to `ChatFullInfoPublicChannel` struct
  - Add `PaidMedia` variant to `MediaKind` and `ExternalReplyInfoKind` enums
  - Add `TelegramAds` variant to `TransactionPartner` enum
  - Add `invoice_payload` field to `TransactionPartnerUser` struct

- Support for TBA 7.7 ([#1357](https://github.com/teloxide/teloxide/pull/1357))
  - Add `TelegramTransactionId` struct
  - Add `RefundedPayment` struct and relevant `Message` variant

- Support for TBA 7.8 ([#1360](https://github.com/teloxide/teloxide/pull/1360))
  - Add `has_main_web_app` field to `Me` struct
  - Add `business_connection_id` to `pin_chat_message` and `unpin_chat_message` methods

- Support for TBA 7.9 ([#1361](https://github.com/teloxide/teloxide/pull/1361))
  - Add `business_connection_id` field to `send_paid_media` method
  - Add `paid_media` field to `TransactionPartnerUser` class
  - Add `subscription_period` and `subscription_price` fields to `ChatInviteLink` class
  - Add `create_chat_subscription_invite_link` and `edit_chat_subscription_invite_link` methods
  - Add `until_date` field to `ChatMemberKind::Member`

- Support for TBA 7.10 ([#1366](https://github.com/teloxide/teloxide/pull/1366))
  - Add `purchased_paid_media` field to `Update` struct
  - Add `PurchasedPaidMedia` variant to `AllowedUpdate` enum
  - Add `PaidMediaPurchased` struct for `purchased_paid_media` field
  - Add `prize_star_count` field to `GiveawayCreated`, `Giveaway`, `GiveawayWinners` and `ChatBoostSourceGiveaway` structs
  - Add `is_star_giveaway` field to `GiveawayCompleted` struct
  - Add `payload` field to `send_paid_media` method
  - Add `paid_media_payload` field to `TransactionPartnerUser` struct

- Support for TBA 7.11 ([#1367](https://github.com/teloxide/teloxide/pull/1367))
  - Add `CopyTextButton` struct and `CopyText` variant to `InlineKeyboardButtonKind`
  - Add `copy_text_button` method impl to `InlineKeyboardButton`
  - Add `allow_paid_broadcast` field to `send_message`, `send_photo`, `send_video`, `send_animation`, `send_audio`, `send_document`, `send_paid_media`, `send_sticker`, `send_video_note`, `send_voice`, `send_location`, `send_venue`, `send_contact`, `send_poll`, `send_dice`, `send_invoice`, `send_game`, `send_media_group` and `copy_message` methods
  - Add `TransactionPartnerTelegramApi` struct and `TelegramApi` variant to `TransactionPartner` enum

- Support for TBA 8.0 ([#1369](pr1369))
  - Add `business_connection_id` and `subscription_period` parameters to the `createInvoiceLink` method
  - Add `subscription_expiration_date`, `is_recurring` and `is_first_recurring` fields to the `SuccessfulPayment` struct
  - Add `editUserStarSubscription` TBA method
  - Add `subscription_period` field to the `TransactionPartnerUser` struct
  - Add `setUserEmojiStatus` TBA method
  - Add `PreparedInlineMessage` struct
  - Add `savePreparedInlineMessage` TBA method
  - Add `GiftId`, `Gift` and `Gifts` structs
  - Add `getAvailableGifts` and `sendGift` TBA methods
  - Add `gift` field to `TransactionPartnerUser` struct

### Changed

- New id types ([#1153](https://github.com/teloxide/teloxide/pull/1153))
  - Changed `id` field to `PollId` in `PollAnswer` and in `Poll`
  - Changed `id` field to `CallbackQueryId` in `CallbackQuery` and in `answer_callback_query` method
  - Changed `id` field to `FileId` in `File`, `InputFile::file_id` method and in `get_file` method
  - Changed `unique_id` field to `FileUniqueId` in `File`
  - Changed `small_file_id` and `big_file_id` to `FileId` in `ChatPhoto`
  - Changed `small_file_unique_id` and `big_file_unique_id` to `FileUniqueId` in `ChatPhoto`
  - Changed `inline_query_result_cached_...` structs to use `FileId`
  - Changed `id` field to `PreCheckoutQueryId` in `PreCheckoutQuery` and in `answer_pre_checkout_query` method
  - Changed `id` field to `ShippingQueryId` in `ShippingQuery` and in `answer_shipping_query` method
  - Changed `id` field to `InlineQueryId` in `InlineQuery` and in `answer_inline_query` method
  - Changed `boost_id` field to `BoostId` in `ChatBoost` and in `ChatBoostRemoved`
  - Changed `background_custom_emoji_id`, `profile_background_custom_emoji_id`, `emoji_status_custom_emoji_id` fields to `Option<CustomEmojiId>` in `ChatFullInfo`
  - Changed `icon_custom_emoji_id` field to `Option<CustomEmojiId>` in `ForumTopic`, `ForumTopicEdited` and in `ForumTopicCreated`
  - Changed `icon_custom_emoji_id` field to `CustomEmojiId` in `create_forum_topic` and `edit_forum_topic` methods
  - Changed `custom_emoji_ids` field to `Vec<CustomEmojiId>` in `get_custom_emoji_stickers` method
  - Changed `custom_emoji_id` field to `CustomEmojiId` in `set_custom_emoji_sticker_set_thumbnail` method
  - Changed `custom_emoji_id` field and/or return type to `CustomEmojiId` in `MessageEntityKind::CustomEmoji` and `MessageEntity::custom_emoji` method, `ReactionType::CustomEmoji` and `ReactionType::custom_emoji_id` method, `StickerKind::CustomEmojiId` and `StickerKind::custom_emoji_id` method
  - Changed `media_group_id` field to `MediaGroupId` in `MediaAudio`, `MediaVideo`, `MediaPhoto` and `MediaDocument`
  - Changed return type of `Message::media_group_id` to `Option<&MediaGroupId>`
  - Changed `message_effect_id` field to `EffectId` in `send_animation`, `send_audio`, `send_contact`, `send_dice`, `send_document`, `send_game`, `send_invoice`, `send_location`, `send_media_group`, `send_message`, `send_photo`, `send_sticker`, `send_venue`, `send_video`, `send_video_note` and `send_voice` methods
  - Changed `message_effect_id` field to `EffectId` in `MessageCommon`
  - Changed return type of `MessageCommon::effect_id` method to `Option<&EffectId>`

- Support for TBA 7.6 ([#1356](pr1356))
  - Update documentation of the `copyMessage` and `copyMessages` methods
  - Update documentation of the `MenuButton::WebApp` enum variant

- MSRV (Minimal Supported Rust Version) was bumped from `1.80` to `1.82` ([#1358](https://github.com/teloxide/teloxide/pull/1358))

- Support for TBA 7.9 ([#1361](https://github.com/teloxide/teloxide/pull/1361))
    - Fixed return type of `revoke_chat_invite_link` and `editChatInviteLink` from `String` to `ChatInviteLink`

- Support for TBA 8.0 ([#1369](pr1369))
  - `StickerKind`, `Sticker`, `MaskPoint` and `MaskPosition` now implement `Eq` and `Hash` traits
  - Put `TransactionPartnerUser` in `TransactionPartner` behind the `Box`

[pr1356]: https://github.com/teloxide/teloxide/pull/1356
[pr1369]: https://github.com/teloxide/teloxide/pull/1369

## 0.11.2 - 2025-04-04

### Fixed

- Stack overflow issues using the `stacker` crate ([PR 1320](https://github.com/teloxide/teloxide/pull/1320))

## 0.11.1 - 2025-03-30

### Fixed

- Fixed docs build ([PR 1311](https://github.com/teloxide/teloxide/pull/1311))

## 0.11.0 - 2025-03-29

### Added

- Support for TBA 7.1 ([#1131](pr1131))
  - Updated docs for `can_post_stories`, `can_edit_stories` and `can_delete_stories` admin privileges
  - Add `ChatBoostAdded` and `StoryId` structs
  - Add `ChatBoostAdded` variant to `MessageKind` enum
  - Add `sender_boost_count` and `reply_to_story` fields to `MessageCommon` struct
  - Add `chat` and `id` fields to `Story` struct
  - Add `unrestrict_boost_count` and `custom_emoji_sticker_set_name` fields to `PublicChatSupergroup` struct
  - Add `boost_added` and `reply_to_story` getters to `Message` struct
  - Add `unrestrict_boost_count` and `custom_emoji_sticker_set_name` getters to `Chat` struct

- Support for TBA 7.2 ([#1146](pr1146))
  - Update documentation of `SendSticker` method
  - Add `is_from_offline` field to `MessageCommon` struct
  - Add `can_connect_to_business` field to `Me` struct
  - Add `personal_chat` field to `ChatPrivate` struct
  - Add `ReplaceStickerInSet` and `GetBusinessConnection` methods
  - Add `Birthdate` struct and corresponding field `birthdate` in `ChatPrivate`
  - Add `request_name`, `request_username` and `request_photo` fields to `KeyboardButtonRequestUsers` struct
  - Add `request_title`, `request_username` and `request_photo` fields to `KeyboardButtonRequestChat` struct
  - Add `SharedUser` struct
  - Add `title`, `username` and `photo` fields to `ChatShared` struct
  - Add `format` field to `InputSticker` struct
  - Add `format` parameter to `SetStickerSetThumbnail` method
  - Add `BusinessConnectionId` struct
  - Add `business_connection_id` parameter to `SendMessage`, `SendPhoto`, `SendVideo`, `SendAnimation`, `SendAudio`, `SendDocument`, `SendSticker`, `SendVideoNote`, `SendVoice`, `SendLocation`, `SendVenue`, `SendContact`, `SendPoll`, `SendDice`, `SendGame`, and `SendMediaGroup` methods
  - Add `sender_business_bot` and `business_connection_id` fields to `Message` struct
  - Add `BusinessIntro` struct and corresponding field `business_intro` to `ChatPrivate` struct
  - Add `BusinessLocation` struct and corresponding field `business_location` to `ChatPrivate` struct
  - Add `BusinessOpeningHoursInterval` and `BusinessOpeningHours` structs and corresponding field `business_opening_hours` to `ChatPrivate` struct
  - Add `BusinessConnection` struct
  - Add `BusinessMessagesDeleted` struct
  - Add `BusinessConnection`, `BusinessMessage`, `EditedBusinessMessage` and `DeletedBusinessMessages` variants to `UpdateKind` enum

- `ApiError::BotKickedFromChannel` ([#1157][pr1157])
- `sender_boost_count` method to the `Message` struct ([#1264][pr1264])
- `From<&Message> for MessageId` impl ([#1271][pr1271])
- `protect_content` parameter to the `sendVoice` method ([#1265][pr1265])

- Support for TBA 7.3 ([#1159](pr1159))
  - Add `via_join_request` field to `ChatMemberUpdated` struct
  - Add `LivePeriod` enum and replace `u32` with it in all `live_period` fields
  - Add `live_period` parameter to `editMessageLiveLocation` method
  - Add `question_entities` field to `Poll` struct
  - Add `text_entities` filed to `PollOption` struct
  - Add `question_parse_mode` and `question_entities` parameters to `sendPoll` method
  - Add `InputPollOption` struct
  - Add `Percentage` struct
  - Add `BackgroundFill` and `BackgroundType` enum
  - Add `ChatBackground` variant to `MessageKind` enum
  - Add `max_reaction_count` field to `ChatFullInfo` struct
  - Add `is_group_chat` syntax sugar for `ChatFullInfo` struct
  - Document that .MP3 and .M4A files can be used as voice messages

- Support for TBA 7.4 ([#1280](pr1280))
  - Add `refundStarPayment` TBA method
  - Add `effect_id` field to the `MessageCommon` struct
  - Add `message_effect_id` parameter to `sendMessage`, `sendPhoto`, `sendVideo`, `sendAnimation`, `sendAudio`, `sendDocument`, `sendSticker`, `sendVideoNote`, `sendVoice`, `sendLocation`, `sendVenue`, `sendContact`, `sendPoll`, `sendDice`, `sendInvoice`, `sendGame`, and `sendMediaGroup` methods
  - Add `show_caption_above_media` field to `MediaAnimation`, `MediaPhoto`, `MediaVideo`, `InputMediaPhoto`, `InputMediaVideo`, `InputMediaAnimation`, `InlineQueryResultGif`, `InlineQueryResultMpeg4Gif`, `InlineQueryResultPhoto`, `InlineQueryResultVideo`, `InlineQueryResultCachedGif`, `InlineQueryResultCachedMpeg4Gif`, `InlineQueryResultCachedPhoto` and `InlineQueryResultCachedVideo` structs
  - Add `show_caption_above_media` parameter to `sendPhoto`, `sendVideo`, `sendAnimation`, `copyMessage` and `editMessageCaption` methods
  - Add `ExpandableBlockquote` message entity

- Support for TBA 7.5 ([#1281](pr1281))
  - Add `StarTransactions`, `StarTransaction`, `TransactionPartner` and `RevenueWithdrawalState` structs
  - Add `getStarTransactions` TBA method
  - Add `iter_star_transactions` method to the `BotMessagesExt` trait. It allows to iterate over all StarTransactions automatically
  - Add `business_connection_id` parameter to `editMessageText`, `editMessageMedia`, `editMessageCaption`, `editMessageLiveLocation`, `stopMessageLiveLocation`, `editMessageReplyMarkup` and `stopPoll` methods

[pr1157]: https://github.com/teloxide/teloxide/pull/1157
[pr1264]: https://github.com/teloxide/teloxide/pull/1264
[pr1271]: https://github.com/teloxide/teloxide/pull/1271
[pr1265]: https://github.com/teloxide/teloxide/pull/1265

### Changed

- `MaybeAnonymousUser` type introduced, which replaced `PollAnswer::voter: Voter` and `MessageReactionUpdated::{user, actor_chat}` in `MessageReactionUpdated`([#1134][pr1134])
- Environment bumps: ([#1147][pr1147])
  - MSRV (Minimal Supported Rust Version) was bumped from `1.70.0` to `1.80.0`
  - Some dependencies was bumped: `reqwest` to `0.12.7` and `ron` to `0.8.1`
  - `tokio` version was explicitly specified as `1.39` and feature `io-util` was enabled for it
- `[u8; 3]` sometimes used for RGB values was replaced with dedicated `Rgb` struct: ([#1151][pr1151])
  - `serde_rgb` module from `types.rs` file was removed
  - `CreateForumTopic`, `ForumTopicCreated` and `ForumTopic` structs now use `Rgb` instead of `[u8; 3]` for `icon_color` field
  - Added `rgb` crate dependency to Cargo.toml
  - Added `Rgb` struct with `From` implementation for `RGB8` type from popular `rgb` crate

- Support for TBA 7.2 ([#1146](pr1146))
  - Remove `flags` field from `StickerSet` struct
  - Remove `sticker_format` parameter from `CreateNewStickerSet` method
  - Wrap `Public` variant of `ChatKind` in `Box`
  - Replaced `user_ids` with `users` in `UsersShared` struct

- Remove a useless generic type in the `KeyboardMarkup::selective` function ([#1176][pr1176])

- Support for TBA 7.3 ([#1159](pr1159))
  - Change `options` parameter type in method `sendPoll` to `InputPollOption`
  - Move most of the fields and methods from `Chat` to `ChatFullInfo` struct
  - Return `ChatFullInfo` struct from `getChat` method instead of `Chat`

- Support for TBA 7.4 ([#1280](pr1280))
  - Update documentation on `provider_token` fields
  - `provider_token` field in `InputMessageContentInvoice` struct and `sendInvoice` and `createInvoiceLink` methods is now optional ([#1306](pr1306))

- Support for TBA 7.5 ([#1281](pr1281))
  - Update documentation on `InlineKeyboardButton` struct

[pr1131]: https://github.com/teloxide/teloxide/pull/1131
[pr1134]: https://github.com/teloxide/teloxide/pull/1134
[pr1146]: https://github.com/teloxide/teloxide/pull/1146
[pr1147]: https://github.com/teloxide/teloxide/pull/1147
[pr1151]: https://github.com/teloxide/teloxide/pull/1151
[pr1176]: https://github.com/teloxide/teloxide/pull/1176
[pr1280]: https://github.com/teloxide/teloxide/pull/1280
[pr1281]: https://github.com/teloxide/teloxide/pull/1281
[pr1306]: https://github.com/teloxide/teloxide/pull/1306

### Removed

- `Currency` enum removed, its usages replaced with `String`.

- Support for TBA 7.3 ([#1159](pr1159))
  - Remove some degraded functionality (because of `Chat` to `ChatFullInfo` migration):
    - `fn mentioned_users` from `chat_member_updated.rs` lost ability to track chat users
    - `fn mentioned_users` from `chat_join_request.rs` was removed completely
    - `fn mentioned_users` from `Message` lost ability to track chat users (e.g. from pins) and chat users from forward
    - `fn mentioned_users_rec` was removed from `Chat` and not included in `ChatFullInfo` struct

[pr1159]: https://github.com/teloxide/teloxide/pull/1159

## 0.10.1 - 2024-08-17

### Fixed
- Issue, when using `ReplyParameters` and multipart-requests involving file-sending it failed with `unimplemented error` ([#1136][pr1136], issue [#1135][issue1135])

[pr1136]: https://github.com/teloxide/teloxide/pull/1136
[issue1135]: https://github.com/teloxide/teloxide/issues/1135

## 0.10.0 - 2024-08-16

### Added

- `ChatPermission::can_*` helper functions ([#851][pr851])
- `mentioned_users` functions for `CallbackQuery`, `Chat`, `ChatJoinRequest`, `ChatMemberUpdated`, `Game`, `Message`, `Poll`, `Update` which return all contained `User` instances ([#850][pr850])
- `Message::video_chat_participants_invited` ([#850][pr850])
- `Update::from`, a replacement for `Update::user` ([#850][pr850])
- `Seconds` type, which represents a duration is seconds ([#859][pr859])
- `VideoChatEnded::duration` field that was previously missed ([#859][pr859])
- `ThreadId` newtype over `MessageId`, used for identifying reply threads ([#887][pr887])
- `ChatId::as_user` ([#905][pr905])
- Implement `PartialEq<ChatId> for UserId` and `PartialEq<UserId> for ChatId` ([#905][pr905])
- `ChatId::{MIN, MAX}` ([#905][pr905])
- Missing `Message` getters ([#982][pr982]):
  - `message_auto_delete_timer_changed`
  - `write_access_allowed`
  - `forum_topic_created`
  - `forum_topic_edited`
  - `forum_topic_closed`
  - `forum_topic_reopened`
  - `general_forum_topic_hidden`
  - `general_forum_topic_unhidden`
  - `video_chat_scheduled`
  - `video_chat_started`
  - `video_chat_ended`
  - `web_app_data`
- `is_delete_chat_photo`, `is_group_chat_created`, `is_super_group_chat_created`, `is_channel_chat_created` functions to `Message` ([#982][pr982])
- Support for TBA 6.5  ([#954][pr954])
  - Add `can_send_audios`, `can_send_documents`, `can_send_photos`, `can_send_videos`, `can_send_video_notes`, and `can_send_voice_notes` to `ChatPermissions` and `Restricted`
  - Add `use_independent_chat_permissions` optional parameter to `restrict_chat_member` and `set_chat_permissions`
  - Add `user_chat_id` field to `ChatJoinRequest`
  - Add `KeyboardButtonRequestChat` and `ChatShared` types
  - Add `RequestChat` variant to `ButtonRequest`
  - Add `ChatShared` variant to `MessageKind`
  - Add `shared_chat` method to `Message`
  - Add `KeyboardButtonRequestUser` and `UserShared` types
  - Add `RequestUser` variant to `ButtonRequest`
  - Add `UserShared` variant to `MessageKind`
  - Add `shared_user` method to `Message`
- Support for TBA 6.6 ([#1040](pr1040))
  - Add methods for working with bot's description:
    - `set_my_description`
    - `get_my_description`
    - `set_my_short_description`
    - `get_my_short_description`
  - Add methods for working with sticker sets:
    - `set_custom_emoji_sticker_set_thumbnail`
    - `set_sticker_set_title`
    - `delete_sticker_set`
    - `set_sticker_emoji_list`
    - `set_sticker_keywords`
    - `set_sticker_mask_position`
  - Add parameter `emoji` to the `send_sticker` method to specify an emoji for just uploaded stickers
  - Add support for the creation of custom emoji sticker sets in `create_new_sticker_set`
  - Add parameter `needs_repainting` to the `create_new_sticker_set` methodto automatically change the color of emoji based on context (e.g., use text color in messages, accent color in statuses, etc.)
  - Add field `needs_repainting` to the `Sticker` struct
  - Add support for the creation of sticker sets with multiple initial stickers in `create_new_sticker_set` by replacing the parameters `sticker`, `emojis` and `mask_position` with the parameters `stickers` and `sticker_format`.
  - Add support for .WEBP files in `create_new_sticker_set` and `add_sticker_to_set`
  - Add support for .WEBP, .TGS, and .WEBM files in `upload_sticker_file` by replacing the parameter `png_sticker` with the parameters `sticker` and `sticker_format`
  - Add the ability to specify search keywords for stickers added to sticker sets
  - Add new type `StickerFormatFlags` with fields `is_animated` and `is_video`
  - Add new method `Sticker::format` which returns the format of the sticker, the format is determined by the `StickerFormatFlags` of the `Sticker`
  - Add missing fields `{InlineQueryResultGif, InlineQueryResultMpeg4Gif}::thumbnail_mime_type`
- Support for TBA 6.7 ([#1086](pr1086))
  - Add support for launching [Web Apps](https://core.telegram.org/bots/webapps) from inline query results by replacing the parameters `switch_pm_text` and `switch_pm_parameter` of the method `answer_inline_query` with the parameter `button` of type `InlineQueryResultsButton`
  - Add new fields:
    - `web_app_name` to `WriteAccessAllowed`
    - `switch_inline_query_chosen_chat` of the type `SwitchInlineQueryChosenChat` to `InlineKeyboardButton`
    - `via_chat_folder_invite_link` to `ChatMemberUpdated`
  - Add methods for working with bot's name:
    - `set_my_name`
    - `get_my_name`
  - Add the ability to specify custom emoji entities using `HTML` and `MarkdownV2` formatting options for bots that purchased additional usernames on [Fragment](https://fragment.com/)
- Support for TBA 6.8 ([#1087](pr1087))
  - Add the `MediaKind::Story`
  - Add new fields
    - `PollAnswer::voter` to support anonymous poll answers in chats
    - `emoji_status_expiration_date` to `Chat` as part of the future `ChatFullInfo` type TBA type
  - Add the `unpin_all_general_forum_topic_messages` method
- Support for TBA 6.9 ([#1095](pr1095))
  - Add `can_post_stories`, `can_edit_stories` and `can_delete_stories` fields to `ChatMemberKind::Administrator`, `ChatAdministratorRights` and `PromoteChatMember`
  - Add `from_request` and `from_attachment_menu` fields to `WriteAccessAllowed`
- Support for TBA 7.0 ([#1101](pr1101))
  - Reactions:
    - Add `ReactionType` enum
    - Add `MessageReactionUpdated` and `MessageReactionCountUpdated` structs
    - Add `MessageReaction` and `MessageReactionCount` variants to `UpdateKind` enum
    - Add `filter_message_reaction_updated` and `filter_message_reaction_count_updated` filters to `UpdateFilterExt` trait
    - Add `set_message_reaction` TBA method to `Requester` trait
    - Add `available_reactions` field to `Chat` struct
  - Replies 2.0
    - Add the fields `MessageCommon::{external_reply, quote}` of types `ExternalReplyInfo` and `TextQuote` respectively
  - Link Preview Customization
    - `disable_web_page_preview` replaced with `link_preview_options`:
      - Remove `disable_web_page_preview` field from `send_message` and `send_message` TBA methods and `InputMessageContentText` struct
      - Add `LinkPreviewOptions` struct
      - Add `link_preview_options` field to `InputMessageContentText` and `Message` structs
      - Add `link_preview_options` field to `send_message` and `send_message` TBA methods
  - Multiple Message Actions
    - Add TBA methods `delete_messages`, `forward_messages` and `copy_messages` to `Requester` trait
  - Chat Boost
    - Add `ChatBoostSource` enum
    - Add `ChatBoost`, `ChatBoostUpdated`, `ChatBoostRemoved` and `UserChatBoosts` structs
    - Add `ChatBoost` and `RemovedChatBoost` variants to `UpdateKind` enum
    - Add `filter_chat_boost` and `filter_removed_chat_boost` filters to `UpdateFilterExt` trait
    - Add `get_user_chat_boosts` TBA method to `Requester` trait
  - Giveaway:
    - Add `Giveaway`, `GiveawayCreated`, `GiveawayWinners` and `GiveawayCompleted` structs
    - Add `Giveaway`, `GiveawayCreated`, `GiveawayWinners` and `GiveawayCompleted` variants to `MessageKind` enum
    - Add `giveaway`, `giveaway_created`, `giveaway_winners` and `giveaway_completed` getters to `Message`
  - Other Changes
    - Add fields `ChafFullInfo::{has_visible_history, accent_color_id, background_custom_emoji_id, profile_accent_color_id, profile_background_custom_emoji_id}`
  - Add `RequestId` type
  - Add `CallbackQuery::regular_message` getter

[pr851]: https://github.com/teloxide/teloxide/pull/851
[pr887]: https://github.com/teloxide/teloxide/pull/887
[pr905]: https://github.com/teloxide/teloxide/pull/905
[pr982]: https://github.com/teloxide/teloxide/pull/982
[pr1040]: https://github.com/teloxide/teloxide/pull/1040
[pr1086]: https://github.com/teloxide/teloxide/pull/1086
[pr1087]: https://github.com/teloxide/teloxide/pull/1087
[pr1095]: https://github.com/teloxide/teloxide/pull/1095
[pr1101]: https://github.com/teloxide/teloxide/pull/1101

### Fixed

- Return types of `edit_message_live_location_inline`, `stop_message_live_location_inline`, and `set_game_score_inline`: `Message` => `True` ([#854][pr854])
- Remove `latitude` and `longitude` parameters from `stop_message_live_location` and `stop_message_live_location_inline` ([#854][pr854])
- Fix the type of `photo_size`,`photo_width` and `photo_height` in the `send_invoice` method ([#936][pr936])
- Fix roundtrip de/serialization of `InlineQueryResult` ([#990][pr990])
- Deserialization of `ApiError::CantParseEntities` ([#839][pr839])
- Deserialization of empty (content-less) messages that can sometimes appear as a part of callback query ([#850][pr850], issue [#873][issue873])
- Type of `chat_id` in `send_game`: `u32` => `ChatId` ([#1066][pr1066])
- `Requester::Err` was bounded to the `AsResponseParameters`. In case of `RetryAfter(..)` errors the polling is paused for the specified delay instead of falling into the backoff strategy ([#1113][pr1113])
- `SendPoll` documentation ([#1101][pr1101], issue [#1058][issue1058])
- `from`, `sender_chat` and `is_topic_message` are moved into the `Message` from the `MessageCommon` ([#1101][pr1101], issue [#945][issue945]). Initially [#946][pr946]
- Add support for `blockquote` entity in received messages + in `MarkdownV2` and `HTML` ([#1101][pr1101], issue [#1062][issue1062])

[pr839]: https://github.com/teloxide/teloxide/pull/839
[pr879]: https://github.com/teloxide/teloxide/pull/879
[issue873]: https://github.com/teloxide/teloxide/issues/873
[pr854]: https://github.com/teloxide/teloxide/pull/854
[pr936]: https://github.com/teloxide/teloxide/pull/936
[pr990]: https://github.com/teloxide/teloxide/pull/990
[pr990]: https://github.com/teloxide/teloxide/pull/990
[pr1066]: https://github.com/teloxide/teloxide/pull/1066
[pr1113]: https://github.com/teloxide/teloxide/pull/1113

### Changed

- Types of `Option<bool>` fields of `KeyboardMarkup`, `KeyboardRemove` and `ForceReply` to `bool` ([#853][pr853])
- Type of `KeyboardMarkup::input_field_placeholder`: `Option<String>` => `String` ([#853][pr853])
- The following fields now use `Seconds` type instead of `u32`, `u16` or `Duration` ([#859][pr859])
  - `Animation::duration`
  - `Audio::duration`
  - `Chat::message_auto_delete_time`
  - `Chat::slow_mode_delay`
  - `InlineQueryResultLocation::live_period`
  - `Location::live_period`
  - `MessageAutoDeleteTimerChanged::message_auto_delete_time`
  - `Poll::open_period`
  - `Video::duration`
  - `VideoNote::duration`
  - `Voice::duration`
- `RequestError::MigrateToChatId` single fields type to `ChatId` ([#859][pr859])
- `RequestError::RetryAfter` single fields type to `Seconds` ([#859][pr859])
- `CallbackGame`, `ForumTopicClosed`, `ForumTopicReopened`, `GeneralForumTopicHidden`, `GeneralForumTopicUnhidden` and `WriteAccessAllowed` structures
  are now defined as named (`struct S {}`) instead of unit (`struct S;`) in order to fix their deserialization ([#876][pr876])
- `Download` now uses GAT feature on the `Fut` and `Err` associated types, instead of a lifetime on the whole trait ([#885][pr885])
- Renamed `ForumTopic::message_thread_id` into `thread_id` ([#887][pr887])
- `ForumTopic::thread_id` and `Message::thread_id` now use `ThreadId` instead of `i32` ([#887][pr887])
- `message_thread_id` method parameters now use `ThreadId` instead of `i32` ([#887][pr887])
- `DiceEmoji` variant order ([#887][pr887])
- `Dice::value` now use `u8`, instead of `i32` ([#887][pr887])
- `Invoice::total_amount`, `LabeledPrice::amount`, `PreCheckoutQuery::total_amount`, `SuccessfulPayment::total_amount` now use `u32`, instead of `i32` ([#887][pr887])
- `Forward::message_id` and `Message::forward_from_message_id` now use `MessageId` instead of `i32` ([#887][pr887])
- `Poll::total_voter_count` and `PollOption::voter_count` now use `u32` instead of `i32` ([#887][pr887])
- `PollAnswer::option_ids` now use `u8` instead of `i32` ([#887][pr887])
- Use `u32` for sizes and `Seconds` for timespans in `InlineQueryResult*` ([#887][pr887])
- `SendGame::reply_to_message_id`, `SendSticker::reply_to_message_id` and `SendInvoice::reply_to_message_id` now use `MessageId` instead of `i32` ([#887][pr887])
- Use `UpdateId` for `Update::id` ([#892][pr892])
- MSRV (Minimal Supported Rust Version) was bumped from `1.64.0` to `1.68.0` ([#950][pr950])
- Add proper support for `edit_message_caption_inline`, `copy_message`, `answer_inline_query`, `answer_web_app_query`, `send_media_group`, `edit_message_media`, and `edit_message_media_inline` to `DefaultParseMode` adaptor ([#961][pr961])
  - Note that now `DefaultParseMode` sets the default on `send`, instead of request creation
  - `DefaultParseMode` now also requires that the supported requests implement `Clone` (as a user you should not notice anything changing)
- Methods of the Message type: `delete_chat_photo`, `group_chat_created`, `super_group_chat_created`, `channel_chat_created`, `chat_migration`, `migrate_to_chat_id`, `migrate_from_chat_id` now return shared reference instead of owned value inside `Option` ([#982][pr982])
- Methods `delete_chat_photo`, `group_chat_created`, `super_group_chat_created`, `channel_chat_created` now return appropriate structs not `Option<True>` ([#982][pr982])
- MSRV (Minimal Supported Rust Version) was bumped from `1.68.0` to `1.70.0` ([#996][pr996])
- Changes in the existing API to support TBA6.6 ([#1040](pr1040))
  - `InputSticker` was changed from enum to the struct
  - `{Animation, Audio, Document, Sticker, Video, VideoNote, InputMediaAnimation, InputMediaAudio, InputMediaDocument, InputMediaVideo, StickerSet}::thumb` has been renamed to `thumbnail`
  - `{SendAnimation, SendAudio, SendDocument, SendSticker,  SendVideo, SendVideoNote}::thumb` has been renamed to`thumbnail`
  - Now `StickerFormat` is defined as the enum with the variants: `Static`, `Video`, `Animated`, so the previous variant `Raster` has been renamed to `Static`
  - Method `StickerFormat::is_raster` has been renamed to `StickerFormat::is_static`
  - Methods `StickerSet::{format, is_static, is_animated, is_video}` are deprecated now, due to the breaking change in TBA 7.2 API (which removes `StickerFormatFlags::{is_video, is_animated}` from the `StickerSet` class)
  - Method `set_sticker_set_thumb` and it's parameter `thumb` have been renamed to `set_sticker_set_thumbnail` and `thumbnail` respectively
  - Fields `{InlineQueryResultArticle, InlineQueryResultContact, InlineQueryResultDocument, InlineQueryResultLocation, InlineQueryResultVenue}::{thumb_url, thumb_width, thumb_height}` have been renamed to `{thumbnail_url, thumbnail_width, thumbnail_height}` respectively
  - Field `{InlineQueryResultPhoto, InlineQueryResultVideo, InlineQueryResultGif, InlineQueryResultMpeg4Gif}::thumb_url` has been renamed to `thumbnail_url`
- Support for TBA 7.0 ([#1101](pr1101))
  - Replies 2.0
    - Parameter `reply_parameters` of type `ReplyParameters` replaces parameters `reply_to_message_id` and `allow_sending_without_reply` in the methods:
      - `copy_message`
      - `send_message`
      - `send_photo`
      - `send_video`
      - `send_animation`
      - `send_audio`
      - `send_document`
      - `send_sticker`
      - `send_video_note`
      - `send_voice`
      - `send_location`
      - `send_venue`
      - `send_contact`
      - `send_poll`
      - `send_dice`
      - `send_invoice`
      - `send_game`
      - `send_media_group`
  - Request for multiple users
    - Struct `KeyboardButtonRequestUser` was renamed to `KeyboardButtonRequestUsers` + added field `max_quantity` to it
    - Field `KeyboardButton::request_user` was renamed to `request_users`
    - `MessageUserShared` was renamed to `MessageUsersShared`
  - Other Changes
    - `Message::pinned_message` and `CallbackQuery::message` now have `MaybeInaccessibleMessage` type
    - Field `emoji_status_custom_emoji_id` is allowed in non-private chats (moved to the `ChatFullInfo`)
    - Struct `Forward` was replaced by `MessageOrigin` in `MessageCommon`
  - `RequestId` replaces `i32` in `ChatShared` and `KeyboardButtonRequestChat` structs


[pr852]: https://github.com/teloxide/teloxide/pull/853
[pr859]: https://github.com/teloxide/teloxide/pull/859
[pr876]: https://github.com/teloxide/teloxide/pull/876
[pr885]: https://github.com/teloxide/teloxide/pull/885
[pr892]: https://github.com/teloxide/teloxide/pull/892
[pr950]: https://github.com/teloxide/teloxide/pull/950
[pr961]: https://github.com/teloxide/teloxide/pull/961
[pr996]: https://github.com/teloxide/teloxide/pull/996

### Deprecated

- `Update::user`, use `Update::from` instead ([#850][pr850])
- `Message::from()` and `Message::sender_chat()` in favour of fields with the same name([initially #946][pr946][#1101][pr1101])

[pr850]: https://github.com/teloxide/teloxide/pull/850
[pr946]: https://github.com/teloxide/teloxide/pull/946

### Removed

- Remove `can_send_media_messages` from `ChatPermissions` ([#954][pr954])
- Remove `can_send_media_messages` field from `Restricted` ([#954][pr954])
- Previously deprecated items ([#1013][pr1013])
  - `AutoSend` bot adaptor
  - `ChatMemberKind::is_kicked` (use `is_banned` instead)
  - `ChatMemberKind::is_creator` (use `is_owner` instead)
  - `ChatMemberKind::{can_change_info, can_pin_messages, can_invite_users, can_manage_topics, can_send_polls, can_add_web_page_previews, can_send_other_messages, can_send_media_messages, can_send_messages}` (match on `ChatMemberKind` yourself)
  - `ChatMemberStatus::is_present` (use `ChatMemberKind::is_present` instead)
  - `InlineKeyboardButton::{text, kind}`
  `teloxide::dispatching::{update_listeners, repls}` (use `reloxide::{update_listeners, repls}` instead)
  - `Dispatcher::setup_ctrlc_handler` (use `enable_ctrlc_handler` on the builder instead)
  - `BotCommands::ty` and `repls::{commands_repl, commands_repl_with_listener}` (use `CommandsRepl::{repl, repl_with_listener}` instead)
  - `Message::chat_id` (use `.chat.id`)
  - `Update::user` (use `Update::from`)
  - `update_listeners::polling` (use `Polling::builder` instead)

[pr954]: https://github.com/teloxide/teloxide/pull/954
[pr1013]: https://github.com/teloxide/teloxide/pull/1013


## 0.9.1 - 2023-02-15

### Fixed

- `Update::user` now handles channel posts, chat member changes and chat join request updates correctly ([#835][pr835])
- In cases when `teloxide` can't deserialize an update, error now includes the full json value ([#826][pr826])
- Deserialization of topic messages ([#830][pr830])

[pr835]: https://github.com/teloxide/teloxide/pull/835
[pr826]: https://github.com/teloxide/teloxide/pull/826
[pr830]: https://github.com/teloxide/teloxide/pull/830

### Added

- `ApiError::ImageProcessFailed` ([#825][pr825])

[pr825]: https://github.com/teloxide/teloxide/pull/825

## 0.9.0 - 2023-01-17

### Changed

- The methods `ChatMember::{can_pin_messages, can_invite_users, can_change_info}` now take into account the permissions of `Restricted` chat member kind ([#764][pr764])
- The method `ChatMemberKind::is_present` now takes into account the value of `Restricted::is_member` field ([#764][pr764])
- The following functions were made `#[must_use]`:
  - `MaskPoint::{new, point}`
  - `StickerKind::{premium_animation, mask_position, custom_emoji_id}`
- `Option<bool>` fields of `Administrator` are now `bool` ([#800][pr800]):
  - `can_post_messages`
  - `can_edit_messages`
  - `can_pin_messages`
  - `can_manage_topics`
- `ApiError::NotFound` is replaced with `ApiError::InvalidToken` which correctly parses all currently known errors caused by invalid bot tokens ([#998][pr998])

[pr998]: https://github.com/teloxide/teloxide/pull/998

### Added

- `Restricted::{is_member, can_change_info, can_invite_users, can_pin_messages, can_send_polls}` fields ([#764][pr764])
- `ChatMember::can_send_polls` method ([#764][pr764])
- Support for Telegram Bot API [version 6.3](https://core.telegram.org/bots/api#november-5-2022) ([#789][pr789])
- Support for Telegram Bot API [version 6.4](https://core.telegram.org/bots/api#december-30-2022) ([#809][pr809])

[pr764]: https://github.com/teloxide/teloxide/pull/764
[pr764]: https://github.com/teloxide/teloxide/pull/789
[pr800]: https://github.com/teloxide/teloxide/pull/800
[pr809]: https://github.com/teloxide/teloxide/pull/809

### Deprecated

- `ChatMemberKind` methods ([#800][pr800]):
  - `can_change_info`
  - `can_invite_users`
  - `can_pin_messages`
  - `can_send_messages`
  - `can_send_media_messages`
  - `can_send_other_messages`
  - `can_send_polls`
  - `can_add_web_page_previews`
- `ChatMemberStatus::is_present` method ([#800][pr800])

### Fixed

- `ChatMemberKind::can_manage_chat` method now correctly returns `false` for non owner/administrator users ([#800][pr800])

## 0.8.0 - 2022-10-03

### Added

- Support for Telegram Bot API [version 6.2](https://core.telegram.org/bots/api#august-12-2022) ([#251][pr251])

[pr251]: https://github.com/teloxide/teloxide-core/pull/251

### Changed

- Removed `file_` prefix from `File` and `FileMeta` fields [#255][pr255]
- `Animation`, `Audio`, `Document`, `PassportFile`, `PhotoSize`, `Video`, `VideoNote` and `Voice` now contain `FileMeta` instead of its fields ([#253][pr253])
  - Combined with `File` fields renaming, instead of `.file_size` you can write `.file.size` and similarly with other fields
- **You can now `.await` any `Request`!** ([#249][pr249])
  - `Request` now requires `Self: IntoFuture`
  - There is no need for `AutoSend` anymore
- MSRV (Minimal Supported Rust Version) was bumped from `1.58.0` to `1.64.0`
- Message id parameters and fields now use `MessageId` type instead of `i32` ([#254][pr254])
- Refactored `Sticker` and related types ([#251][pr251])

[pr253]: https://github.com/teloxide/teloxide-core/pull/253
[pr254]: https://github.com/teloxide/teloxide-core/pull/254
[pr255]: https://github.com/teloxide/teloxide-core/pull/255

### Removed

- Methods for creating `InlineQuery` ([#246][pr244])

[pr244]: https://github.com/teloxide/teloxide-core/pull/246

### Fixed

- `SetWebhook` request can now properly send certificate ([#250][pr250])
- Serialization of `InputSticker::Webm` ([#252][pr252])

[pr250]: https://github.com/teloxide/teloxide-core/pull/250
[pr252]: https://github.com/teloxide/teloxide-core/pull/252

### Deprecated

- `AutoSend` adaptor ([#249][pr249])

[pr249]: https://github.com/teloxide/teloxide-core/pull/249

## 0.7.1 - 2022-08-19

### Fixed

- `ErasedRequester<E>` now implements `Clone` even if `E` is not `Clone` ([#244][pr244])

[pr244]: https://github.com/teloxide/teloxide-core/pull/244

### Added

- `From<ApiError>`, `From<DownloadError>` and `From<std::io::Error>` impls for `RequestError` ([#241][pr241])

[pr241]: https://github.com/teloxide/teloxide-core/pull/241

### Changed

- More functions are now marked with `#[must_use]` ([#242][PR242])

[pr242]: https://github.com/teloxide/teloxide-core/pull/242

## 0.7.0 - 2022-07-19

### Added

- `InlineKeyboardButton::{pay, login, web_app, callback_game, pay}` constructors ([#231][pr231])
- Support for Telegram Bot API [version 6.1](https://core.telegram.org/bots/api#june-20-2022) ([#233][pr233])
- `StickerKind` that is now used instead of `is_animated` and `is_video` fields of `Sticker` and `StickerSet` ([#238][pr238])

[pr238]: https://github.com/teloxide/teloxide-core/pull/238

### Changed

- `InlineKeyboardButtonKind::Pay`'s only field now has type `True` ([#231][pr231])
- `file_size` fields are now always `u32` ([#237][pr237])
- `File` is now split into `File` and `FileMeta`, the latter is used in `UploadStickerFile` and `Sticker::premium_animation` ([#237][pr237])

[pr237]: https://github.com/teloxide/teloxide-core/pull/237

### Deprecated

- `InlineKeyboardButton::{text, kind}` functions ([#231][pr231])

[pr231]: https://github.com/teloxide/teloxide-core/pull/231
[pr233]: https://github.com/teloxide/teloxide-core/pull/233

### Removed

- `ChatPrivate::type_` field ([#232][pr232])

[pr232]: https://github.com/teloxide/teloxide-core/pull/232

## 0.6.3 - 2022-06-21

### Fixed

- Fix `Message::parse_caption_entities` ([#229][pr229])

[pr229]: https://github.com/teloxide/teloxide-core/pull/229

## 0.6.2 - 2022-06-16

### Fixed

- Fix `ChatPrivate` serialization ([#226][pr226])
- Build with particular crates versions (enable `"codec"` feature of `tokio-util`) ([#225][pr225])
- Remove trailing `/` from `Message::url` (on ios it caused problems) ([#223][pr223])
- Fix incorrect panic in `User::is_channel` ([#222][pr222])

[pr226]: https://github.com/teloxide/teloxide-core/pull/226
[pr225]: https://github.com/teloxide/teloxide-core/pull/225
[pr222]: https://github.com/teloxide/teloxide-core/pull/222

### Added

- `Message::{url_of, comment_url, comment_url_of, url_in_thread, url_in_thread_of}` functions ([#223][pr223])
- Utilities to parse message entities (see `Message::parse_entities`) ([#217][pr217])

[pr223]: https://github.com/teloxide/teloxide-core/pull/223
[pr212]: https://github.com/teloxide/teloxide-core/pull/212

## 0.6.1 - 2022-06-02

### Fixed

- Deserialization of `File` when `file_path` or `file_size` are missing ([#220][pr220])
- Correct how `NotFound` and `UserDeactivated` errors are deserialized ([#219][pr219])

[pr220]: https://github.com/teloxide/teloxide-core/pull/220
[pr219]: https://github.com/teloxide/teloxide-core/pull/219

### Added

- `is_*` methods to `ChatMemberStatus` analogous to the `ChatMember{,Kind}` methods ([#216][pr216])
- `ChatId` and `UserId` to the prelude ([#212][pr212])

[pr216]: https://github.com/teloxide/teloxide-core/pull/216
[pr212]: https://github.com/teloxide/teloxide-core/pull/212

## 0.6.0 - 2022-04-25

### Added

- Support for Telegram Bot API [version 6.0](https://core.telegram.org/bots/api#april-16-2022) ([#206][pr206], [#211][pr211])
  - Note that some field were renamed
- Shortcut methods for `MessageEntity` ([#208][pr208], [#210][pr210])

[pr208]: https://github.com/teloxide/teloxide-core/pull/208
[pr206]: https://github.com/teloxide/teloxide-core/pull/206
[pr210]: https://github.com/teloxide/teloxide-core/pull/210
[pr211]: https://github.com/teloxide/teloxide-core/pull/211

### Changed

- Make `KeyboardMarkup` creation more convenient ([#207][pr207])
  - Accept `IntoIterator` in `KeyboardMarkup::append_row`.
  - Accept `Into<String>` instead of `String` in `InlineKeyboardButton::{url, callback, switch_inline_query, switch_inline_query_current_chat}`.

[pr207]: https://github.com/teloxide/teloxide-core/pull/207

## 0.5.1 - 2022-04-18

### Fixed

- Document the `errors` module.

## 0.5.0 - 2022-04-13

### Added

- `errors` module and `errors::AsResponseParameters` trait ([#130][pr130])
- `UserId::{url, is_anonymous, is_channel, is_telegram}` convenience functions ([#197][pr197])
- `User::{tme_url, preferably_tme_url}` convenience functions ([#197][pr197])
- `Me::username` and `Deref<Target = User>` implementation for `Me` ([#197][pr197])
- `Me::{mention, tme_url}` ([#197][pr197])
- `AllowedUpdate::ChatJoinRequest` ([#201][pr201])
- `ChatId::{is_user, is_group, is_channel_or_supergroup}` functions [#198][pr198]

[pr197]: https://github.com/teloxide/teloxide-core/pull/197
[pr198]: https://github.com/teloxide/teloxide-core/pull/198
[pr201]: https://github.com/teloxide/teloxide-core/pull/201

### Changed

- `user.id` now uses `UserId` type, `ChatId` now represents only _chat id_, not channel username, all `chat_id` function parameters now accept `Recipient` [**BC**]
- Improve `Throttling` adaptor ([#130][pr130])
  - Freeze when getting `RetryAfter(_)` error
  - Retry requests that previously returned `RetryAfter(_)` error
- `RequestError::RetryAfter` now has a `Duration` field instead of `i32`

### Fixed

- A bug in `Message::url` implementation ([#198][pr198])
- Fix never ending loop that caused programs that used `Throttling` to never stop, see issue [#535][issue535] ([#130][pr130])

[issue535]: https://github.com/teloxide/teloxide/issues/535
[pr130]: https://github.com/teloxide/teloxide-core/pull/130

## 0.4.5 - 2022-04-03

### Fixed

- Hide bot token in errors ([#200][200])

[200]: https://github.com/teloxide/teloxide-core/pull/200

## 0.4.4 - 2022-04-21

### Added

- `WrongFileIdOrUrl` and `FailedToGetUrlContent` errors ([#188][pr188])
- `NotFound` error ([#190][pr190])
- `HasPayload::with_payload_mut` function ([#189][pr189])

[pr188]: https://github.com/teloxide/teloxide-core/pull/188
[pr189]: https://github.com/teloxide/teloxide-core/pull/189
[pr190]: https://github.com/teloxide/teloxide-core/pull/190

## 0.4.3 - 2022-03-08

### Added

- `User::is_telegram` function ([#186][pr186])

[pr186]: https://github.com/teloxide/teloxide-core/pull/186

### Fixed

- `Update::chat()` now returns `Some(&Chat)` for `UpdateKind::ChatMember`, `UpdateKind::MyChatMember`,
  `UpdateKind::ChatJoinRequest` ([#184][pr184])
- `get_updates` timeouts (partially revert buggy [#180][pr180]) ([#185][pr185])

[pr184]: https://github.com/teloxide/teloxide-core/pull/184
[pr185]: https://github.com/teloxide/teloxide-core/pull/185

## 0.4.2 - 2022-02-17 [yanked]

### Deprecated

- `Message::chat_id` use `.chat.id` field instead ([#182][pr182])

[pr182]: https://github.com/teloxide/teloxide-core/pull/182

### Fixed

- Serialization of `SendPoll::type_` (it's now possible to send quiz polls) ([#181][pr181])

[pr181]: https://github.com/teloxide/teloxide-core/pull/181

### Added

- `Payload::timeout_hint` method to properly handle long running requests like `GetUpdates` ([#180][pr180])

[pr180]: https://github.com/teloxide/teloxide-core/pull/180

## 0.4.1 - 2022-02-13

### Fixed

- Deserialization of `UntilDate` ([#178][pr178])

[pr178]: https://github.com/teloxide/teloxide-core/pull/178

## 0.4.0 - 2022-02-03

### Added

- `ApiError::TooMuchInlineQueryResults` ([#135][pr135])
- `ApiError::NotEnoughRightsToChangeChatPermissions` ([#155][pr155])
- Support for 5.4 telegram bot API ([#133][pr133])
- Support for 5.5 telegram bot API ([#143][pr143], [#164][pr164])
- Support for 5.6 telegram bot API ([#162][pr162])
- Support for 5.7 telegram bot API ([#175][pr175])
- `EditedMessageIsTooLong` error ([#109][pr109])
- `UntilDate` enum and use it for `{Restricted, Banned}::until_date` ([#117][pr117])
- `Limits::messages_per_min_channel` ([#121][pr121])
- `media_group_id` field to `MediaDocument` and `MediaAudio` ([#139][pr139])
- `caption_entities` method to `InputMediaPhoto` ([#140][pr140])
- `User::is_anonymous` and `User::is_channel` functions ([#151][pr151])
- `UpdateKind::Error` ([#156][pr156])

[pr109]: https://github.com/teloxide/teloxide-core/pull/109
[pr117]: https://github.com/teloxide/teloxide-core/pull/117
[pr121]: https://github.com/teloxide/teloxide-core/pull/121
[pr135]: https://github.com/teloxide/teloxide-core/pull/135
[pr139]: https://github.com/teloxide/teloxide-core/pull/139
[pr140]: https://github.com/teloxide/teloxide-core/pull/140
[pr143]: https://github.com/teloxide/teloxide-core/pull/143
[pr151]: https://github.com/teloxide/teloxide-core/pull/151
[pr155]: https://github.com/teloxide/teloxide-core/pull/155
[pr156]: https://github.com/teloxide/teloxide-core/pull/156
[pr162]: https://github.com/teloxide/teloxide-core/pull/162
[pr164]: https://github.com/teloxide/teloxide-core/pull/164
[pr175]: https://github.com/teloxide/teloxide-core/pull/175

### Changed

- Refactor `InputFile` ([#167][pr167])
  - Make it an opaque structure, instead of enum
  - Add `read` constructor, that allows creating `InputFile` from `impl AsyncRead`
  - Internal changes
- Refactor errors ([#134][pr134])
  - Rename `DownloadError::NetworkError` to `Network`
  - Rename `RequestError::ApiError` to `Api`
  - Remove `RequestError::Api::status_code` and rename `RequestError::Api::kind` to `0` (struct to tuple struct)
  - Rename `RequestError::NetworkError` to `Network`
  - Implement `Error` for `ApiError`
- Use `url::Url` for urls, use `chrono::DateTime<Utc>` for dates in types ([#115][pr115])
- Mark `ApiError` as `non_exhaustive` ([#125][pr125])
- `InputFile` and related structures now do **not** implement `PartialEq`, `Eq` and `Hash` ([#133][pr133])
- How forwarded messages are represented ([#151][pr151])
- `RequestError::InvalidJson` now has a `raw` field with raw json for easier debuggability ([#150][pr150])
- `ChatPermissions` is now bitflags ([#157][pr157])
- Type of `WebhookInfo::ip_address` from `Option<String>` to `Option<std::net::IpAddr>` ([#172][pr172])
- Type of `WebhookInfo::allowed_updates` from `Option<Vec<String>>` to `Option<Vec<AllowedUpdate>>` ([#174][pr174])

[pr115]: https://github.com/teloxide/teloxide-core/pull/115
[pr125]: https://github.com/teloxide/teloxide-core/pull/125
[pr134]: https://github.com/teloxide/teloxide-core/pull/134
[pr150]: https://github.com/teloxide/teloxide-core/pull/150
[pr157]: https://github.com/teloxide/teloxide-core/pull/157
[pr167]: https://github.com/teloxide/teloxide-core/pull/167
[pr172]: https://github.com/teloxide/teloxide-core/pull/172
[pr174]: https://github.com/teloxide/teloxide-core/pull/174

### Fixed

- Deserialization of chat migrations, see issue [#427][issue427] ([#143][pr143])
- Type of `BanChatMember::until_date`: `u64` -> `chrono::DateTime<Utc>` ([#117][pr117])
- Type of `Poll::correct_option_id`: `i32` -> `u8` ([#119][pr119])
- Type of `Poll::open_period`: `i32` -> `u16` ([#119][pr119])
- `Throttle` adaptor not honouring chat/min limits ([#121][pr121])
- Make `SendPoll::type_` optional ([#133][pr133])
- Bug with `caption_entities`, see issue [#473][issue473]
- Type of response for `CopyMessage` method ([#141][pr141], [#142][pr142])
- Bad request serialization when the `language` field of `MessageEntityKind::Pre` is `None` ([#145][pr145])
- Deserialization of `MediaKind::Venue` ([#147][pr147])
- Deserialization of `VoiceChat{Started,Ended}` messages ([#153][pr153])
- Serialization of `BotCommandScope::Chat{,Administrators}` ([#154][pr154])

[pr119]: https://github.com/teloxide/teloxide-core/pull/119
[pr133]: https://github.com/teloxide/teloxide-core/pull/133
[pr141]: https://github.com/teloxide/teloxide-core/pull/141
[pr142]: https://github.com/teloxide/teloxide-core/pull/142
[pr143]: https://github.com/teloxide/teloxide-core/pull/143
[pr145]: https://github.com/teloxide/teloxide-core/pull/145
[pr147]: https://github.com/teloxide/teloxide-core/pull/147
[pr153]: https://github.com/teloxide/teloxide-core/pull/153
[pr154]: https://github.com/teloxide/teloxide-core/pull/154
[issue473]: https://github.com/teloxide/teloxide/issues/473
[issue427]: https://github.com/teloxide/teloxide/issues/427

### Removed

- `get_updates_fault_tolerant` method and `SemiparsedVec` ([#156][pr156])

## 0.3.3 - 2021-08-03

### Fixed

- Compilation with `nightly` feature (use `type_alias_impl_trait` instead of `min_type_alias_impl_trait`) ([#108][pr108])

[pr108]: https://github.com/teloxide/teloxide-core/pull/108

## 0.3.2 - 2021-07-27

### Added

- `ErasedRequester` bot adaptor, `ErasedRequest` struct, `{Request, RequesterExt}::erase` functions ([#105][pr105])
- `Trace` bot adaptor ([#104][pr104])
- `HasPayload`, `Request` and `Requester` implementations for `either::Either` ([#103][pr103])

[pr103]: https://github.com/teloxide/teloxide-core/pull/103
[pr104]: https://github.com/teloxide/teloxide-core/pull/104
[pr105]: https://github.com/teloxide/teloxide-core/pull/105

## 0.3.1 - 2021-07-07

- Minor documentation tweaks ([#102][pr102])
- Remove `Self: 'static` bound on `RequesterExt::throttle` ([#102][pr102])

[pr102]: https://github.com/teloxide/teloxide-core/pull/102

## 0.3.0 - 2021-07-05

### Added

- `impl Clone` for {`CacheMe`, `DefaultParseMode`, `Throttle`} ([#76][pr76])
- `DefaultParseMode::parse_mode` which allows to get currently used default parse mode ([#77][pr77])
- `Throttle::{limits,set_limits}` functions ([#77][pr77])
- `Throttle::{with_settings,spawn_with_settings}` and `throttle::Settings` ([#96][pr96])
- Getters for fields nested in `Chat` ([#80][pr80])
- API errors: `ApiError::NotEnoughRightsToManagePins`, `ApiError::BotKickedFromSupergroup` ([#84][pr84])
- Telegram bot API 5.2 support ([#86][pr86])
- Telegram bot API 5.3 support ([#99][pr99])
- `net::default_reqwest_settings` function ([#90][pr90])

[pr75]: https://github.com/teloxide/teloxide-core/pull/75
[pr77]: https://github.com/teloxide/teloxide-core/pull/77
[pr76]: https://github.com/teloxide/teloxide-core/pull/76
[pr80]: https://github.com/teloxide/teloxide-core/pull/80
[pr84]: https://github.com/teloxide/teloxide-core/pull/84
[pr86]: https://github.com/teloxide/teloxide-core/pull/86
[pr90]: https://github.com/teloxide/teloxide-core/pull/90
[pr96]: https://github.com/teloxide/teloxide-core/pull/96
[pr99]: https://github.com/teloxide/teloxide-core/pull/99

### Changed

- `Message::url` now returns links to messages in private groups too ([#80][pr80])
- Refactor `ChatMember` methods ([#74][pr74])
  - impl `Deref<Target = ChatMemberKind>` to make `ChatMemberKind`'s methods callable directly on `ChatMember`
  - Add `ChatMemberKind::is_{creator,administrator,member,restricted,left,kicked}` which check `kind` along with `is_privileged` and `is_in_chat` which combine some of the above.
  - Refactor privilege getters
- Rename `ChatAction::{RecordAudio => RecordVoice, UploadAudio => UploadVoice}` ([#86][pr86])
- Use `url::Url` for urls, use `chrono::DateTime<Utc>` for dates ([#97][pr97])

[pr74]: https://github.com/teloxide/teloxide-core/pull/74
[pr97]: https://github.com/teloxide/teloxide-core/pull/97

### Fixed

- telegram_response: fix issue `retry_after` and `migrate_to_chat_id` handling ([#94][pr94])
- Type of `PublicChatSupergroup::slow_mode_delay` field: `Option<i32>`=> `Option<u32>` ([#80][pr80])
- Add missing `Chat::message_auto_delete_time` field ([#80][pr80])
- Output types of `LeaveChat` `PinChatMessage`, `SetChatDescription`, `SetChatPhoto` `SetChatTitle`, `UnpinAllChatMessages` and `UnpinChatMessage`: `String` => `True` ([#79][pr79])
- `SendChatAction` output type `Message` => `True` ([#75][pr75])
- `GetChatAdministrators` output type `ChatMember` => `Vec<ChatMember>` ([#73][pr73])
- `reqwest` dependency bringing `native-tls` in even when `rustls` was selected ([#71][pr71])
- Type of `{Restricted,Kicked}::until_date` fields: `i32` => `i64` ([#74][pr74])
- Type of `PhotoSize::{width,height}` fields: `i32` => `u32` ([#100][pr100])

[pr71]: https://github.com/teloxide/teloxide-core/pull/71
[pr73]: https://github.com/teloxide/teloxide-core/pull/73
[pr75]: https://github.com/teloxide/teloxide-core/pull/75
[pr79]: https://github.com/teloxide/teloxide-core/pull/79
[pr94]: https://github.com/teloxide/teloxide-core/pull/94
[pr100]: https://github.com/teloxide/teloxide-core/pull/100

## 0.2.2 - 2020-03-22

### Fixed

- Typo: `ReplyMarkup::{keyboad => keyboard}` ([#69][pr69])
  - Note: method with the old name was deprecated and hidden from docs

[pr69]: https://github.com/teloxide/teloxide-core/pull/69

## 0.2.1 - 2020-03-19

### Fixed

- Types fields privacy (make fields of some types public) ([#68][pr68])
  - `Dice::{emoji, value}`
  - `MessageMessageAutoDeleteTimerChanged::message_auto_delete_timer_changed`
  - `PassportElementError::{message, kind}`
  - `StickerSet::thumb`

[pr68]: https://github.com/teloxide/teloxide-core/pull/68

## 0.2.0 - 2020-03-16

### Changed

- Refactor `ReplyMarkup` ([#pr65][pr65]) (**BC**)
  - Rename `ReplyMarkup::{InlineKeyboardMarkup => InlineKeyboard, ReplyKeyboardMarkup => Keyboard, ReplyKeyboardRemove => KeyboardRemove}`
  - Add `inline_kb`, `keyboad`, `kb_remove` and `force_reply` `ReplyMarkup` constructors
  - Rename `ReplyKeyboardMarkup` => `KeyboardMarkup`
  - Rename `ReplyKeyboardRemove` => `KeyboardRemove`
  - Remove useless generic param from `ReplyKeyboardMarkup::new` and `InlineKeyboardMarkup::new`
  - Change parameters order in `ReplyKeyboardMarkup::append_to_row` and `InlineKeyboardMarkup::append_to_row`
- Support telegram bot API version 5.1 (see it's [changelog](https://core.telegram.org/bots/api#march-9-2021)) ([#pr63][pr63]) (**BC**)
- Support telegram bot API version 5.0 (see it's [changelog](https://core.telegram.org/bots/api#november-4-2020)) ([#pr62][pr62]) (**BC**)

[pr62]: https://github.com/teloxide/teloxide-core/pull/62
[pr63]: https://github.com/teloxide/teloxide-core/pull/63
[pr65]: https://github.com/teloxide/teloxide-core/pull/65

### Added

- `GetUpdatesFaultTolerant` - fault tolerant version of `GetUpdates` ([#58][pr58]) (**BC**)
- Derive `Clone` for `AutoSend`.

[pr58]: https://github.com/teloxide/teloxide-core/pull/58

### Fixed

- Make `MediaContact::contact` public ([#pr64][pr64])
- `set_webhook` signature (make `allowed_updates` optional) ([#59][pr59])
- Fix typos in payloads ([#57][pr57]):
  - `get_updates`: `offset` `i64` -> `i32`
  - `send_location`: make `live_period` optional
- `send_contact` signature (`phone_number` and `first_name` `f64` => `String`) ([#56][pr56])

[pr56]: https://github.com/teloxide/teloxide-core/pull/56
[pr57]: https://github.com/teloxide/teloxide-core/pull/57
[pr59]: https://github.com/teloxide/teloxide-core/pull/59
[pr64]: https://github.com/teloxide/teloxide-core/pull/64

### Removed

- `Message::text_owned` ([#pr62][pr62]) (**BC**)

### Changed

- `NonStrictVec` -> `SemiparsedVec`.

## 0.1.1 - 2020-02-17

### Fixed

- Remove `dbg!` call from internals ([#53][pr53])

[pr53]: https://github.com/teloxide/teloxide-core/pull/53

## 0.1.0 - 2020-02-17

### Added

- `#[non_exhaustive]` on `InputFile` since we may want to add new ways to send files in the future ([#49][pr49])
- `MultipartPayload` for future proofing ([#49][pr49])
- Support for `rustls` ([#24][pr24])
- `#[must_use]` attr to payloads implemented by macro ([#22][pr22])
- forward-to-deref `Requester` impls ([#39][pr39])
- `Bot::{set_,}api_url` methods ([#26][pr26], [#35][pr35])
- `payloads` module
- `RequesterExt` trait which is implemented for all `Requester`s and allows easily wrapping them in adaptors
- `adaptors` module ([#14][pr14])
  - `throttle`, `cache_me`, `auto_send` and `full` crate features
  - Request throttling - opt-in feature represented by `Throttle` bot adapter which allows automatically checking telegram limits ([#10][pr10], [#46][pr46], [#50][pr50])
  - Request auto sending - ability to `.await` requests without need to call `.send()` (opt-in feature represented by `AutoSend` bot adapter, [#8][pr8])
  - `get_me` caching (opt-in feature represented by `CacheMe` bot adapter)
- `Requester` trait which represents bot-clients ([#7][pr7], [#12][pr12], [#27][pr27])
- `{Json,Multipart}Request` the `Bot` requests types ([#6][pr6])
- `Output<T>` alias to `<<T as HasPayload>::Payload as Payload>::Output`
- `Payload`, `HasPayload` and `Request` traits which represent different parts of the request ([#5][pr5])
- `GetUpdatesNonStrict` 'telegram' method, that behaves just like `GetUpdates` but doesn't [#2][pr2]
  fail if one of updates fails to be deserialized
- Move core code here from the [`teloxide`] main repo, for older changes see it's [`CHANGELOG.md`].
  - Following modules were moved:
    - `bot`
    - `requests` [except `requests::respond` function]
    - `types`
    - `errors`
    - `net` [private]
  - `client_from_env` was moved from `teloxide::utils` to crate root of `teloxide-core`
  - To simplify `GetUpdates` request it was changed to simply return `Vec<Update>`
    (instead of `Vec<Result<Update, (Value, serde_json::Error)>>`)

[pr2]: https://github.com/teloxide/teloxide-core/pull/2
[pr5]: https://github.com/teloxide/teloxide-core/pull/5
[pr6]: https://github.com/teloxide/teloxide-core/pull/6
[pr7]: https://github.com/teloxide/teloxide-core/pull/7
[pr8]: https://github.com/teloxide/teloxide-core/pull/8
[pr10]: https://github.com/teloxide/teloxide-core/pull/10
[pr12]: https://github.com/teloxide/teloxide-core/pull/12
[pr14]: https://github.com/teloxide/teloxide-core/pull/14
[pr22]: https://github.com/teloxide/teloxide-core/pull/22
[pr24]: https://github.com/teloxide/teloxide-core/pull/24
[pr26]: https://github.com/teloxide/teloxide-core/pull/26
[pr27]: https://github.com/teloxide/teloxide-core/pull/27
[pr35]: https://github.com/teloxide/teloxide-core/pull/35
[pr39]: https://github.com/teloxide/teloxide-core/pull/39
[pr46]: https://github.com/teloxide/teloxide-core/pull/46
[pr49]: https://github.com/teloxide/teloxide-core/pull/49
[pr50]: https://github.com/teloxide/teloxide-core/pull/50

### Changed

- Cleanup setters in `types::*` (remove most of them) ([#44][pr44])
- Refactor `KeyboardButtonPollType` ([#44][pr44])
- Replace `Into<Vec<_>>` by `IntoIterator<Item = _>` in function arguments ([#44][pr44])
- Update dependencies (including tokio 1.0) ([#37][pr37])
- Refactor file downloading ([#30][pr30]):
  - Make `net` module public
  - Move `Bot::download_file{,_stream}` methods to a new `Download` trait
    - Impl `Download` for all bot adaptors & the `Bot` itself
  - Change return type of `download_file_stream` — return ` Stream<Result<Bytes>>``, instead of  `Future<Result<Stream<Result<Bytes>>>>``
  - Add `api_url` param to standalone versions of `download_file{,_stream}`
  - Make `net::{TELEGRAM_API_URL, download_file{,_stream}}` pub
- Refactor `Bot` ([#29][pr29]):
  - Move default parse mode to an adaptor (`DefaultParseMode`)
  - Remove bot builder (it's not useful anymore, since parse_mode is moved away)
  - Undeprecate bot constructors (`Bot::{new, with_client, from_env_with_client}`)
- Rename `StickerType` => `InputSticker`, `{CreateNewStickerSet,AddStickerToSet}::sticker_type}` => `sticker` ([#23][pr23], [#43][pr43])
- Use `_: IntoIterator<Item = T>` bound instead of `_: Into<Vec<T>>` in telegram methods which accept collections ([#21][pr21])
- Make `MessageDice::dice` pub ([#20][pr20])
- Merge `ApiErrorKind` and `KnownApiErrorKind` into `ApiError` ([#13][pr13])
- Refactor ChatMember ([#9][pr9])
  - Replace a bunch of `Option<_>` fields with `ChatMemberKind`
  - Remove setters (users are not expected to create this struct)
  - Add getters
- Changed internal mechanism of sending multipart requests ([#1][pr1])
- Added `RequestError::Io(io::Error)` to wrap I/O error those can happen while sending files to telegram
- Make all fields of all methods `pub` ([#3][pr3])

[pr1]: https://github.com/teloxide/teloxide-core/pull/1
[pr3]: https://github.com/teloxide/teloxide-core/pull/3
[pr9]: https://github.com/teloxide/teloxide-core/pull/9
[pr13]: https://github.com/teloxide/teloxide-core/pull/13
[pr20]: https://github.com/teloxide/teloxide-core/pull/20
[pr21]: https://github.com/teloxide/teloxide-core/pull/21
[pr23]: https://github.com/teloxide/teloxide-core/pull/23
[pr29]: https://github.com/teloxide/teloxide-core/pull/29
[pr30]: https://github.com/teloxide/teloxide-core/pull/30
[pr37]: https://github.com/teloxide/teloxide-core/pull/37
[pr43]: https://github.com/teloxide/teloxide-core/pull/43

### Removed

- `unstable-stream` feature (now `Bot::download_file_stream` is accessible by default)
- old `Request` trait
- `RequestWithFile`, now multipart requests use `Request`
- Remove all `#[non_exhaustive]` annotations ([#4][pr4])
- Remove `MessageEntity::text_from` because it's wrong ([#44][pr44])

[pr4]: https://github.com/teloxide/teloxide-core/pull/4
[pr44]: https://github.com/teloxide/teloxide-core/pull/44
[`teloxide`]: https://github.com/teloxide/teloxide
[`changelog.md`]: https://github.com/teloxide/teloxide/blob/master/CHANGELOG.md
