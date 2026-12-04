This document describes breaking changes of `teloxide` crate, as well as the ways to update code.
Note that the list of required changes is not fully exhaustive and it may lack something in rare cases.

## unreleased

## 0.28 -> 0.29

### teloxide-core & teloxide

- **`EditMessageCaptionInline` & `EditMessageLiveLocationInline` new fields:**
  - Added `show_caption_above_media: Option<bool>` to `EditMessageCaptionInline` and `live_period: Option<LivePeriod>` to `EditMessageLiveLocationInline`. Update any exhaustive struct literals.
- **`CacheMe` & `ClearMeRequest`:**
  - `ClearMeRequest<R>` is now generic over any `R: Request` (not restricted to `SetMySettings`), and `CacheMe::SetMyName` is now `ClearMeRequest<B::SetMyName>` so successful `set_my_name` calls also invalidate cached `Me`.
- **`TextQuote::project_rich_texts()`:**
  - Now joins separate quoted rich-text blocks with `\n` (via `RichMessage::project_rich_texts()`) per Bot API 10.4+'s `TextQuote` contract instead of concatenating them without line breaks. Use `RichMessage::project_inline()` if you explicitly need single-line fragment concatenation.
- **`BotMessagesExt::edit_widget_data`:**
  - Added `edit_widget_data` to `BotMessagesExt` (covered by the blanket `impl<R: Requester> BotMessagesExt for R`).

## 0.27 -> 0.28

### teloxide-core & teloxide

- **`Me` / `BotFullInfo` new fields:**
  - `Me` (also aliased as `pub type BotFullInfo = Me;`) gained `active_usernames: Option<Vec<String>>`, `inline_query_placeholder: Option<String>`, `needs_inline_query_location: bool` (`#[serde(default)]`), and `has_topic_sidebar: bool` (`#[serde(default)]`). Update exhaustive `Me` struct literals.
  - `filter_command` and `filter_mention_command` now match all usernames via `Me::all_usernames()`, while `CommandDescriptions::username_from_me` falls back to the first active username (`me.all_usernames().next()`) when the primary username is absent.
- **`WriteAccessAllowed::inviter`:**
  - Added `inviter: Option<User>` to `WriteAccessAllowed`. Update any exhaustive struct literals.
- **`CallbackQueryMode` & `CallbackQuery` without `message`:**
  - Bots enabling `CallbackQueryMode::Auto` or `CallbackQueryMode::Inline` via `bot.set_my_settings().callback_query_mode(...)` receive `CallbackQuery` updates carrying `inline_message_id` with `message: None` even for buttons on regular messages sent by the bot. In such updates, `Update::chat()` and dialogue `GetChatId` return `None`.
- **`CacheMe::set_my_settings`:**
  - `CacheMe<B>` now stores its cached `Me` behind `Arc<RwLock<Option<Me>>>` and invalidates the cached `Me` automatically on successful `set_my_settings` responses (`CacheMe::SetMySettings = ClearMeRequest<B::SetMySettings>`).
- **Custom `Requester` implementations:**
  - Must implement `SetMySettings` associated type and `set_my_settings` method.

## 0.26 -> 0.27

### teloxide-core & teloxide

- **`StoryAreaPosition` renamed to `AreaPosition`:**
  - `StoryAreaPosition` was renamed to `AreaPosition` (matching Bot API 10.4, where `TonWalletCardSticker::position` also uses it). Update any imports or struct names referencing `StoryAreaPosition`.
- **`ReplyParameters`:**
  - `ReplyParameters` gained `quote_rich_texts: Option<Vec<RichText>>` (while preserving `Eq` and `Hash` via `Eq`/`Hash` derives on `RichText*`, `RichMessageButton*`, and `ReplyParameters` itself). Update exhaustive `ReplyParameters` struct literals. When `quote_rich_texts` is non-empty, `ReplyParameters` omits `quote`, `quote_parse_mode`, and `quote_entities` during serialization so Telegram's server parser reads the rich quote cleanly without failing on legacy quote fields.
- **New `#[non_exhaustive]` / enum variants:**
  - Added `UpdateKind::{WidgetQuery, SharedWidgetQuery}`, `AllowedUpdate::{WidgetQuery, SharedWidgetQuery}`, `MessageKind::{PaidMessagesWaived, TonWalletTransfer}`, `MediaKind::Widget`, `ExternalReplyInfoKind::Widget`, `InputMessageContent::{Widget, SharedWidget}`, and `RichTextFormatted::TonAddress`. Update exhaustive `match` arms.
- **New struct fields (`ChatFullInfo`, `ChatFullInfoPrivate`):**
  - Added `share_theme: Option<ChatShareTheme>` to `ChatFullInfo` and `ton_wallet_card: Option<TonWalletCard>` to `ChatFullInfoPrivate` (exposed via `ChatFullInfo::ton_wallet_card()`). Update any exhaustive struct literals.
- **Custom `Requester` / adaptor implementations:**
  - Custom `Requester` and `ErasedRequester` implementations must add `SendWidget` (`send_widget`), `SendSharedWidget` (`send_shared_widget`), `AnswerWidgetQuery` (`answer_widget_query`), `EditMessageWidgetData` (`edit_message_widget_data`), `EditMessageWidgetDataInline` (`edit_message_widget_data_inline`), `EditSharedWidgetData` (`edit_shared_widget_data`), `GetUniqueGift` (`get_unique_gift`), `GetChatShareThemeBackdrops` (`get_chat_share_theme_backdrops`), and `DeleteBusinessAccountGift` (`delete_business_account_gift`).
  - `VerifyUser` and `VerifyChat` stay pass-through on `DefaultParseMode` (they do not inherit a default `custom_description_parse_mode` unless set explicitly, preserving compatibility for existing plain-text descriptions such as `"Acme Inc."` on `MarkdownV2` bots).
- **Optional `chat_id` on ephemeral-capable send methods:**
  - Bot API 10.4 marks `chat_id` server-optional when sending ephemeral callback replies via `ephemeral_message_parameters`. To avoid breaking existing `bot.send_message(chat_id, text)` callers across the 14 ephemeral-capable send methods, `chat_id: Recipient` remains required in the Rust method constructors; callers answering callback-only/inline ephemeral menus may pass a placeholder `ChatId` (such as `ChatId(0)` or `query.from.id.into()`), as documented on `EphemeralMessageParameters::for_callback`.

## 0.25 -> 0.26

### teloxide-core & teloxide

- **`EditEphemeralMessageText` request signature, multipart transport, & `Eq`/`Hash`:**
  - `text` is now optional (`Option<String>`) and `rich_message: Option<InputRichMessage>` was added. `Requester::edit_ephemeral_message_text(chat_id, receiver_user_id, ephemeral_message_id)` and `ErasedRequester::edit_ephemeral_message_text(...)` no longer take `text` positionally; call `.text(...)` or `.rich_message(...)` via `EditEphemeralMessageTextSetters`.
  - Switched `Bot::EditEphemeralMessageText` from `JsonRequest<...>` to `MultipartRequest<...>` (`ErasedRequester` still returns `ErasedRequest<...>`) and dropped `Eq` and `Hash` from `payloads::EditEphemeralMessageText`.
- **New `#[non_exhaustive]` / enum variants:**
  - Added `MessageKind::CommunityChatJoined`, `UpdateKind::StoppedMessageGeneration`, `AllowedUpdate::StoppedMessageGeneration`, `RichTextFormatted::Button`, `RichBlock::{Buttons, ExpandableBlockQuotation, Document}`, and `InputRichBlock::{Buttons, ExpandableBlockQuotation, Document}`. Update exhaustive `match` arms.
- **New struct fields (`InlineKeyboardMarkup`, `KeyboardMarkup`, `ChatAdministratorRights`, `Administrator`, `UniqueGiftInfo`, `RichBlockTable`, `InputRichBlockTable`):**
  - Added `force_reply: bool` (`#[serde(default)]`) to `InlineKeyboardMarkup` and `KeyboardMarkup`, `can_send_welcome_messages: bool` (`#[serde(default)]`) to `ChatAdministratorRights` and `Administrator`, `text: Option<String>`, `entities: Option<Vec<MessageEntity>>`, and `is_private: bool` (`#[serde(default)]`) to `UniqueGiftInfo`, and `is_compact: bool` (`#[serde(default)]`) to `RichBlockTable` and `InputRichBlockTable`. Update exhaustive struct literals.
  - **Expandable block quotations:** `RichBlockExpandableBlockQuotation` and `InputRichBlockExpandableBlockQuotation` use the current `blocks` field layout directly rather than the interim 10.3 `text` field.

## 0.24 -> 0.25

### teloxide-core & teloxide

- **`SendRichMessage` & `EditMessageText` request types:**
  - Switched `Bot::SendRichMessage` and `Bot::EditMessageText` from `JsonRequest<...>` to `MultipartRequest<...>` so attached files inside `InputRichMessage::media` upload via multipart. `ErasedRequester` return types remain `ErasedRequest<...>`; update code matching `Requester::SendRichMessage` or `Requester::EditMessageText` directly as `JsonRequest<...>`.
- **`ReplyParameters`:**
  - `ReplyParameters::message_id` is now `Option<MessageId>` instead of `MessageId` (alongside the new `ephemeral_message_id: Option<EphemeralMessageId>`). Update callers reading `params.message_id` or constructing `ReplyParameters` struct literals. When using `ReplyParameters::ephemeral(ephemeral_message_id)`, the outgoing reply must itself be sent as an ephemeral message (e.g. via `SendMessage::ephemeral_message_parameters` on Bot API 10.3+ servers, as Bot API 10.2 local servers used top-level `receiver_user_id`), otherwise Telegram drops the ephemeral reply target and sends a normal message.
- **`InputRichMessage` & `InputRichMessageContent` (`Eq`, `Hash`, & new fields):**
  - Dropped `Eq` and `Hash` from `InputRichMessage`, `InputRichMessageContent`, `SendRichMessage`, `SendRichMessageDraft`, `EditMessageText`, and `EditMessageTextInline` (because `InputFile` only implements `PartialEq`), and added `blocks: Option<Vec<InputRichBlock>>` and `media: Option<Vec<InputRichMessageMedia>>` to `InputRichMessage`. Update exhaustive struct literals and remove any `HashSet`/`HashMap` keys or `Eq`/`Hash` bounds on these types.
- **New `#[non_exhaustive]` / enum variants:**
  - Added `MessageKind::{CommunityChatAdded, CommunityChatRemoved}`, `UpdateKind::Subscription`, and `AllowedUpdate::Subscription`. Update exhaustive `match` arms.
- **New struct fields (`BotCommand`, `ChatFullInfo`):**
  - Added `is_ephemeral: bool` (`#[serde(default)]`) to `BotCommand` and `community: Option<Community>` to `ChatFullInfo`. Update exhaustive struct literals.
- **Custom `Requester` implementations:**
  - Must implement `EditEphemeralMessageText` (`edit_ephemeral_message_text`), `EditEphemeralMessageMedia` (`edit_ephemeral_message_media`), and `EditEphemeralMessageCaption` (`edit_ephemeral_message_caption`) associated types and methods.

## 0.23 -> 0.24

### teloxide-core & teloxide

- **`EditMessageText` & `EditMessageTextInline`:**
  - `text` is now optional (`Option<String>`) and `rich_message: Option<InputRichMessage>` was added. `Requester::edit_message_text(chat_id, message_id)` and `Requester::edit_message_text_inline(inline_message_id)` no longer take `text` as a positional parameter; pass `.text(...)` or `.rich_message(...)` via the payload setters (or use `BotMessagesExt::edit_text` / `BotMessagesExt::edit_rich_message`).
- **`SendMessageDraft`:**
  - `text` is now optional (`Option<String>`). `Requester::send_message_draft(chat_id, draft_id)` no longer takes `text` positionally; call `.text(...)` when providing draft text.
- **`SendGame`, `SendChecklist`, & `EditMessageChecklist`:**
  - Widened `chat_id` from `ChatId` to `Recipient` in payloads, `Requester`, `Bot`, and `ErasedRequester`. Concrete `ChatId`, `UserId`, and `String` arguments continue to compile via both `Requester` and `ErasedRequester`'s `Requester` impl (`bot.erase().send_game(ChatId(1), ...)`). Generic callers constrained on `C: Into<ChatId>` do not satisfy `Into<Recipient>` and should convert to a concrete `ChatId` first (`let chat_id: ChatId = chat_id.into();`). Direct `ErasedRequester` trait method calls and direct `payloads::{SendGame, SendChecklist, EditMessageChecklist}` struct field consumers must update `ChatId` → `Recipient`.
- **Custom `Requester` implementations:**
  - Must implement `SendRichMessage` (`send_rich_message`), `SendRichMessageDraft` (`send_rich_message_draft`), `AnswerChatJoinRequestQuery` (`answer_chat_join_request_query`), and `SendChatJoinRequestWebApp` (`send_chat_join_request_web_app`) associated types and methods.
- **New `#[serde(untagged)]` / `#[serde(tag = "type")]` enum variants:**
  - Added `InputMessageContent::RichMessage(InputRichMessageContent)` and `InputPollOptionMedia::Link(InputMediaLink)`. Update exhaustive `match` arms.
- **New struct fields (`PollMedia`, `ChatJoinRequest`, `ChatFullInfo`, `Me`):**
  - Added `link: Option<Link>` to `PollMedia`, `query_id: Option<ChatJoinRequestQueryId>` to `ChatJoinRequest`, `guard_bot: Option<User>` to `ChatFullInfo`, and `supports_join_request_queries: bool` (`#[serde(default)]`) to `Me`. Update exhaustive struct literals.

## 0.23.1 -> 0.23.2

### teloxide-core & teloxide

> Non-breaking patch release (`teloxide 0.23.2` / `teloxide-core 0.19.2`) with no signature or API changes.

- **`ChatMemberKind::can_manage_tags()`:** Reverted the `0.23.1` fallback so omitted `Administrator::can_manage_tags` now fails closed (`false`) instead of inheriting `can_pin_messages`, matching Telegram's live Bot API reference.

## 0.23.0 -> 0.23.1

### teloxide-core & teloxide

> This is a pragmatic patch release (`teloxide 0.23.1` / `teloxide-core 0.19.1`) carrying forward-compatibility hardening against live Telegram Bot API 10.5 servers alongside bug fixes. Note the minor enum/Request-type adjustments below:

- **Forward-compatible enums:**
  - Added `MessageEntityKind::{BankCardNumber, TonAddress, Unknown { kind: String }}`, `InlineKeyboardButtonKind::{Disabled(DisabledButton), Unknown}`, and `#[serde(other)] Unknown` variants to `ButtonStyle`, `UniqueGiftOrigin`, and `UniqueGiftModelRarity` so newer Telegram messages and buttons deserialize cleanly instead of degrading to `MessageKind::Empty {}`. Update any exhaustive `match` arms on these enums.
- **Story & Sticker uploads (`PostStory`, `EditStory`, `ReplaceStickerInSet`):**
  - Switched `Bot::PostStory`, `Bot::EditStory`, and `Bot::ReplaceStickerInSet` from `JsonRequest<...>` to `MultipartRequest<...>`, implemented `InputFileLike` for `InputStoryContent`, and marked `PostStory`/`EditStory` `@[multipart = content]` so uploaded files are attached rather than sent as dangling `attach://` strings. Update code matching their associated `Requester` types directly as `JsonRequest<...>`.
- **`Message::photo()` & `Message::filter_photo()`:** `Message::photo()` now also returns `live_photo.photo.as_deref()` when a message has `MediaKind::LivePhoto`, so photo handlers continue receiving live photos with still sizes while `Message::live_photo()` / `filter_live_photo` remain specific to live photos.
- **`ChatPermissions` & `ChatMemberKind::can_manage_tags()` read defaults:** Deserializing `ChatPermissions` now resolves omitted `can_edit_tag` from `can_pin_messages` (matching `can_react_to_messages` defaulting from `can_send_messages`), and `ChatMemberKind::can_manage_tags()` resolves omitted `can_manage_tags` from `can_pin_messages` (superseded in `0.23.2`, where `ChatMemberKind::can_manage_tags()` fails closed to `false`).
- **Guest messages excluded from `GetChatId`:** `GetChatId` now returns `None` for `UpdateKind::GuestMessage` and for `Message` values carrying `guest_query_id` so guest queries do not collide with chat-keyed dialogue state.
- **`Throttle::send_message_draft`:** `send_message_draft` now bypasses per-chat message throttling so streaming previews are not rate-limited against normal messages.
- **Username-less bots (`filter_command` / `filter_mention_command` / `CommandDescriptions::username_from_me`):** No longer panic when `Me::user.username` is `None`; `Me::try_username()` returns `Option<&str>`.

## 0.22 -> 0.23

### teloxide-core & teloxide

- **`Bot::SendPoll`:** Switched from `JsonRequest<payloads::SendPoll>` to `MultipartRequest<payloads::SendPoll>`, and `SendPoll` now implements `MultipartPayload` for nested `InputFile` uploads across `media`, `explanation_media`, and `options[*].media`. Any code matching `SendPoll` directly as `JsonRequest<...>` must update to `MultipartRequest<...>`.
- **Polls (`Poll`, `PollOption`, `InputPollOption`, `SendPoll`):**
  - Removed `Eq` and `Hash` from `Poll` and `PollOption`, removed `PartialEq`, `Eq`, and `Hash` from `SendPoll`, and removed `PartialEq`, `Eq`, `Hash`, and `Deserialize` from `InputPollOption` (`InputPollOptionFormatting` retains `Deserialize`) because `PollMedia` includes `Location`/`Venue` (`f64`) and `InputPollOptionMedia` includes `InputFile`.
  - Added `media: Option<Box<PollMedia>>`, `explanation_media: Option<Box<PollMedia>>`, `members_only: bool` (`#[serde(default)]`), and `country_codes: Option<Vec<String>>` to `Poll`; added `media: Option<Box<PollMedia>>` to `PollOption`; added `media: Option<InputPollOptionMedia>` to `InputPollOption`; added `media`, `explanation_media`, `members_only`, and `country_codes` to `SendPoll`. Update exhaustive struct literals.
- **Guest Mode (`Me`, `Message`, `UpdateKind`, `AllowedUpdate`):**
  - Added `supports_guest_queries: bool` (`#[serde(default)]`) to `Me` and `guest_bot_caller_user`, `guest_bot_caller_chat`, and `guest_query_id` to `Message`. Update exhaustive struct literals.
  - Added `UpdateKind::GuestMessage(Message)` and `AllowedUpdate::GuestMessage`. Update exhaustive `match` arms.
- **Live Photos (`MediaKind`, `ExternalReplyInfoKind`, `InputMedia`, `PaidMedia`, `InputPaidMedia`):**
  - Added `MediaKind::LivePhoto(MediaLivePhoto)` (ordered before `MediaKind::Photo`), `ExternalReplyInfoKind::LivePhoto(LivePhoto)` (ordered before `ExternalReplyInfoKind::Photo`), `InputMedia::LivePhoto(InputMediaLivePhoto)`, `PaidMedia::LivePhoto(Box<PaidMediaLivePhoto>)`, and `InputPaidMedia::LivePhoto(Box<InputPaidMediaLivePhoto>)`. Update exhaustive `match` arms.
- **Chat Management (`Restricted` / `ChatPermissions`):**
  - Added `can_react_to_messages: bool` (`#[serde(default)]`) to `Restricted` and `ChatPermissions::REACT_TO_MESSAGES` (`1 << 15`). `ChatPermissionsRaw` always serializes explicit booleans for `can_edit_tag` and `can_react_to_messages` — **action required:** update existing `set_chat_permissions` / `restrict_chat_member` permission sets to include `ChatPermissions::REACT_TO_MESSAGES` (and `ChatPermissions::EDIT_TAG` when `PIN_MESSAGES` is set) unless you intend to revoke them. Update exhaustive `Restricted` struct literals.
- **Custom `Requester` implementations:** Must implement `DeleteAllMessageReactions`, `DeleteMessageReaction`, `SendLivePhoto`, `AnswerGuestQuery`, `GetManagedBotAccessSettings`, `SetManagedBotAccessSettings`, and `GetUserPersonalChatMessages` associated types and methods.

## 0.21 -> 0.22

### teloxide-core & teloxide

- **Polls v2 (`Poll`, `SendPoll`, `PollOption`, `PollAnswer`):**
  - Replaced `Poll::correct_option_id: Option<u8>` with `Poll::correct_option_ids: Option<Vec<u8>>` and `SendPoll::correct_option_id: Option<u8>` with `SendPoll::correct_option_ids: Option<Vec<u8>>`. Migrate callers using `.correct_option_id(idx)` to `.correct_option_ids([idx])`.
  - Widened `SendPoll::open_period` from `Option<u16>` to `Option<u32>` to accommodate the new 2,628,000-second maximum.
  - Added `allows_revoting: bool`, `description: Option<String>`, and `description_entities: Option<Vec<MessageEntity>>` to `Poll`; added `persistent_id: String` (`#[serde(default)]`), `added_by_user`, `added_by_chat`, and `addition_date` to `PollOption`; added `option_persistent_ids: Vec<String>` (`#[serde(default)]`) to `PollAnswer`; added `allows_revoting`, `shuffle_options`, `allow_adding_options`, `hide_results_until_closes`, `description`, `description_parse_mode`, and `description_entities` to `SendPoll`. Update exhaustive struct literals.
  - `DefaultParseMode` now skips `explanation_parse_mode` / `description_parse_mode` on `SendPoll` when `explanation_entities` / `description_entities` are provided, respectively, and populates `description_parse_mode` when absent.
- **`ReplyParameters` & `MessageCommon`:** Added `poll_option_id: Option<String>` to `ReplyParameters` and `reply_to_poll_option_id: Option<String>` to `MessageCommon`; initialize both to `None` in struct literals.
- **`Me::can_manage_bots`:** Added `can_manage_bots: bool` (`#[serde(default)]`); initialize to `false` in struct literals.
  - Replace `KeyboardButton` request fields (`request_users`, `request_chat`, `request_poll`, `web_app`, `request_managed_bot`): `KeyboardButton` deserialization now validates and rejects payloads specifying conflicting mutually exclusive request fields.
- **New enum variants:** Added `ButtonRequest::RequestManagedBot(KeyboardButtonRequestManagedBot)`, `MessageKind::{ManagedBotCreated, PollOptionAdded, PollOptionDeleted}`, `UpdateKind::ManagedBot(ManagedBotUpdated)`, and `AllowedUpdate::ManagedBot`. Update exhaustive `match` arms.
- **Custom `Requester` implementations:** Must implement `SavePreparedKeyboardButton`, `GetManagedBotToken`, and `ReplaceManagedBotToken` associated types and methods.

## 0.20 -> 0.21

### teloxide-core

- **`ChatMember` fields:** Added `tag: Option<String>` to `Member` and `Restricted`, `can_edit_tag: bool` (`#[serde(default)]`) to `Restricted`, and `can_manage_tags: Option<bool>` to `Administrator`; update exhaustive struct literals (also exposed via `ChatMemberKind::{tag, can_manage_tags}`).
- **`ChatAdministratorRights` fields:** Added `can_manage_tags: Option<bool>` and changed `can_manage_direct_messages` from `bool` to `Option<bool>` (matching group responses that omit it); update struct literals and callers reading `can_manage_direct_messages`.
- **`ChatPermissions::EDIT_TAG`:** Added `EDIT_TAG = 1 << 14`; JSON serialization now includes `"can_edit_tag":false` when unset (matching `can_manage_topics` so Telegram does not default omitted values to `can_pin_messages`).
- **`Message::sender_tag`:** Added `sender_tag: Option<String>`; initialize to `None` in struct literals.
- **`PromoteChatMember::can_manage_tags`:** Added `can_manage_tags: Option<bool>`; initialize to `None` in exhaustive `PromoteChatMember` struct literals.
- **Custom `Requester` implementations:** Must implement `SetChatMemberTag` associated type and `set_chat_member_tag` method.

## 0.19 -> 0.20

### teloxide-core

- **`KeyboardButton` & `InlineKeyboardButton`:** Added `icon_custom_emoji_id: Option<CustomEmojiId>` and `style: Option<ButtonStyle>`. Existing constructors (`new`, `callback`, `url`, etc.) initialize both to `None`, and new `.icon_custom_emoji_id(...)` / `.style(...)` builder methods are provided; update exhaustive struct literals.
- **`Video::qualities`:** Added `qualities: Option<Vec<VideoQuality>>`; initialize to `None` in struct literals.
- **`ChatFullInfoPrivate::first_profile_audio`:** Added `first_profile_audio: Option<Audio>` (also accessible via `ChatFullInfo::first_profile_audio()`); initialize to `None` in struct literals.
- **`Me::allows_users_to_create_topics`:** Added `allows_users_to_create_topics: bool` (`#[serde(default)]`); initialize to `false` in struct literals.
- **`UniqueGift` & `UniqueGiftModel`:** Added `is_burned: bool` (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) to `UniqueGift` and `rarity: Option<UniqueGiftModelRarity>` to `UniqueGiftModel`; update struct literals.
- **`MessageKind` variants:** Added `MessageKind::ChatOwnerLeft(MessageChatOwnerLeft)` and `MessageKind::ChatOwnerChanged(MessageChatOwnerChanged)`; update exhaustive `match` expressions on `MessageKind`.
- **`Bot::SetBusinessAccountProfilePhoto`:** Switched from `JsonRequest<payloads::SetBusinessAccountProfilePhoto>` to `MultipartRequest<payloads::SetBusinessAccountProfilePhoto>`, and `SetBusinessAccountProfilePhoto` now implements `MultipartPayload` for `InputFile` uploads.
- **Custom `Requester` implementations:** Must implement `GetUserProfileAudios`, `SetMyProfilePhoto`, and `RemoveMyProfilePhoto` associated types and methods.

## 0.18 -> 0.19

### teloxide-core

- **`UniqueGiftInfo` resale fields:** Replaced `last_resale_star_count: Option<u32>` with `last_resale_currency: Option<String>` (`"XTR"` or `"TON"`) and `last_resale_amount: Option<u64>`.
- **`UniqueGiftOrigin` variants:** Added `UniqueGiftOrigin::GiftedUpgrade` and `UniqueGiftOrigin::Offer`; update exhaustive matches on `UniqueGiftOrigin`.
- **`GetBusinessAccountGifts` parameters:** Replaced `exclude_limited` setter/field with `exclude_limited_upgradable` and `exclude_limited_non_upgradable`, and added `exclude_from_blockchain`.
- **`MessageKind::GiftUpgradeSent`:** Added `MessageKind::GiftUpgradeSent(MessageGiftUpgradeSent)` (`gift_upgrade_sent: GiftInfo`); update exhaustive matches on `MessageKind`.
- **`UniqueGift::gift_id`:** `UniqueGift` now requires `gift_id: GiftId` alongside new optional fields (`is_premium`, `is_from_blockchain`, `colors`).
- **`AcceptedGiftTypes::gifts_from_channels`:** Added `gifts_from_channels: bool` (defaults to `false` on deserialization of older JSON payloads, serialized unconditionally for outgoing requests).
- **Struct literals:** Initialize newly added fields (`has_topics_enabled` on `Me`, `is_name_implicit` on `ForumTopic`/`ForumTopicCreated`, `is_premium`/`has_colors`/`personal_total_count`/`personal_remaining_count`/`background`/`unique_gift_variant_count` on `Gift`, `is_upgrade_separate`/`unique_gift_number` on `GiftInfo`/`OwnedGiftRegular`, `completed_by_chat` on `ChecklistTask`, `unique_gift_colors`/`paid_message_star_count` on `ChatFullInfo`, and `rating` on `ChatFullInfoPrivate`).
- **Custom `Requester` implementations:** Must implement `SendMessageDraft`, `GetUserGifts`, `GetChatGifts`, and `RepostStory` associated types and methods.

## 0.17 -> 0.18

### teloxide-core

- Add a `MessageEntityKind::DateTime` arm to exhaustive `MessageEntityKind`
  matches.
- When constructing `Message`, initialize `ephemeral_message_id` and
  `receiver_user` to `None` for ordinary messages. Use `Message::receiver_user()`
  to borrow the recipient of an ephemeral message. Its ordinary `Message::id`
  is zero, so use `ephemeral_message_id` for ephemeral edits and deletes.
- Add a `MediaKind::RichMessage` arm to exhaustive `MediaKind` matches.
  Initialize `TextQuote::rich_texts` to `None` when constructing a plain quote.
- Match `Some(kind)` for external reply media and `None` for replies that
  contain only metadata. `ExternalReplyInfo::kind` is now optional.
- Custom `Requester` implementations must provide `EditEphemeralMessageReplyMarkup`
  and `DeleteEphemeralMessage` and their corresponding methods.
- In `SendMessage` struct literals, set `ephemeral_message_parameters` to
  `None` for ordinary sends. The `send_message(chat_id, text)` builder
  continues to take the same arguments.
- `SendMessage::ephemeral_message_parameters` requires Bot API 10.3 or newer.
  Callback-only replies require Bot API 10.4 or newer. Older self-hosted servers
  can ignore the parameter and send a regular message.
- **Upstream `0.17 -> 0.18` changes included in this release:**
  - `ChatFullInfoPublicKind::Supergroup` is now boxed (`Box<ChatFullInfoPublicSupergroup>`).
  - Return and parameter type fixes: `delete_chat_photo` returns `True` (was `String`), `upload_sticker_file` returns `File` (was `FileMeta`), `create_invoice_link` photo dimension parameters take `u32` (was `String`), and `get_game_high_scores` returns `Vec<GameHighScore>` (was `True`).
  - Struct field type fixes: `ChatFullInfo::accent_color_id` is now `u8` (was `Option<u8>`), `PaidMediaPhoto::photo` is now `Vec<PhotoSize>` (was `PhotoSize`), `StickerKind::Regular::premium_animation` is now `Option<File>` (was `Option<FileMeta>`), and `VideoChatParticipantsInvited::users` is now `Vec<User>` (was `Option<Vec<User>>`).
  - Misuse of `command_separator` in a command variant or `separator` without `parse_with = "split"` in `#[derive(BotCommands)]` is now a compile-time error rather than being silently ignored.

## 0.16 -> 0.17

### teloxide

TBA removed `hide_url` field from `InlineQueryResultArticle`. Just don't pass the url instead:

```diff
InlineQueryResultArticle::new(
    "01".to_string(),
    "DuckDuckGo Search".to_string(),
    InputMessageContent::Text(InputMessageContentText::new(format!(
        "https://duckduckgo.com/?q={}",
        q.query
    ))),
)
-.url("https://duckduckgo.com/about".parse().unwrap())
-.hide_url(true)
```

`create_forum_topic` was fixed to only require `chat_id` and `name`, making `icon_color` and `icon_custom_emoji_id` optional

```diff
-bot.create_forum_topic(chat_id, name, icon_color, icon_custom_emoji_id).await
+bot.create_forum_topic(chat_id, name)
+.icon_color(icon_color)
+.icon_custom_emoji_id(icon_custom_emoji_id)
+.await
```

`TransactionPartnerUser` was reworked to have a `kind` field. To access the fields you had you need to call an appropriate getter

```diff
-let invoice_payload = transaction_partner_user.invoice_payload;
+let invoice_payload = transaction_partner_user.invoice_payment().unwrap().invoice_payload;

-let gift = transaction_partner_user.gift;
+let gift = transaction_partner_user.gift_purchase().unwrap().gift;
```

## 0.15 -> 0.16

### teloxide

A lot of previously `String` type ids got their own types. To easily convert into them you can just add `.into()`

```diff
-InputFile::file_id("123456")
+InputFile::file_id("123456".into())
```

Or you could also:

```diff
-InputFile::file_id("123456")
+InputFile::file_id(FileId("123456".to_string()))
```

And borrowed id types will have to be cloned now:

```diff
-bot.answer_callback_query(&q.id).await?;
+bot.answer_callback_query(q.id.clone()).await?;
```

Also `refund_star_payment`, `SuccessfulPayment` and `StarTransaction` switched from `String` to `TelegramTransactionId` in `telegram_payment_charge_id`/`id`:

```diff
-bot.refund_star_payment(user_id, "txn").await?;
+bot.refund_star_payment(user_id, "txn".into()).await?;
```

dptree's handler signature has changed:

```diff
type UpdHandler = Handler<
    'static,
-    DependencyMap,
    core::result::Result<(), Box<dyn std::error::Error + Send + Sync + 'static>>,
    teloxide::dispatching::DpHandlerDescription,
>;
```

## 0.14.1 -> 0.15.0

### teloxide

The `DispatcherBuilder::stack_size` method is now a no-op; you can remove it from your code if you use it:

```diff
Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![/* ... */])
    .default_handler(|upd| async move {
        log::warn!("Unhandled update: {:?}", upd);
    })
    .error_handler(LoggingErrorHandler::with_custom_text(
        "An error has occurred in the dispatcher",
    ))
-    .stack_size(8 * 1024 * 1024)
+
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
```

Some underlying errors in `RequestError` and `DownloadError` are now wrapped in an `Arc` (e.g., `reqwest::Error`, `serde_json::Error` and others). If you happen to construct those variants, you must now wrap them via `Arc::new`:

```diff
- RequestError::Network(my_error)
+ RequestError::Network(Arc::new(my_error))
```

(This is done in order to implement `Clone` for `RequestError` and `DownloadError`.)

Also, note that our examples now contain code with "middlewares" that show how to execute functions _before_ and _after_ some endpoint:
  - [`examples/middlewares.rs`]
  - [`examples/middlewares_fallible.rs`]

[`examples/middlewares.rs`]: crates/teloxide/examples/middlewares.rs
[`examples/middlewares_fallible.rs`]: crates/teloxide/examples/middlewares_fallible.rs

## 0.13 -> 0.14

### teloxide

We have finally introduced three different categories for syntactic sugar:

1. A new trait `RequestReplyExt` that adds `.reply_to(msg)`, equivalent to `.reply_parameters(ReplyParameters::new(msg.id))`

```diff
- bot.send_dice(msg.chat.id).reply_parameters(ReplyParameters::new(msg.id)).await?;
+ bot.send_dice(msg.chat.id).reply_to(msg).await?;
// or
+ bot.send_dice(msg.chat.id).reply_to(msg.id).await?;
```

2. A new trait `RequestLinkPreviewExt` that adds `.disable_link_preview(true)`, equivalent to `.link_preview_options(options)`

```diff
- let options = LinkPreviewOptions {
-     is_disabled: true,
-     url: None,
-     prefer_small_media: false,
-     prefer_large_media: false,
-     show_above_text: false,
- };
- bot.send_message(msg.chat.id, "https://github.com/teloxide/teloxide").link_preview_options(options).await?;
+ bot.send_message(msg.chat.id, "https://github.com/teloxide/teloxide").disable_link_preview(true).await?;
```

3. A new trait `BotMessagesExt` that adds a shorter method for anything that requires both `msg.id` and `msg.chat.id`:

```diff
- bot.edit_message_text(msg.chat.id, msg.id, text).await?;
+ bot.edit_text(msg, text).await?;
```

```diff
- bot.forward_message(to_chat_id, msg.chat.id, msg.id).await?;
+ bot.forward(to_chat_id, msg).await?;
```

```diff
- bot.delete_message(msg.chat.id, msg.id).await?;
+ bot.delete(msg).await?;
```

And others like `bot.edit_live_location`, `bot.stop_live_location`, `bot.set_reaction`, `bot.pin`, `bot.unpin`, `bot.edit_caption`, `bot.edit_media`, `bot.edit_reply_markup`, `bot.stop_poll_message` and `bot.copy` methods

#### Breaking changes introduced by newer TBA versions support

Type of argument `options` in `send_poll` method was changed from `Vec<String>` to `Vec<InputPollOption>`. But `InputPollOption` can be constructed from `String/&str`:

```diff
-let options: Vec<String> = vec!["First".to_owned(), "Second".to_owned(), "Third".to_owned()];
-bot.send_poll(msg.chat.id, "Question", options).await?;
+let options: Vec<InputPollOption> = vec!["First".into(), "Second".into(), "Third".into()];
+bot.send_poll(msg.chat.id, "Question", options).await?;
```

`getChat` method now returns `ChatFullInfo` struct instead of `Chat` and most of the fields and methods was moved from `Chat` to `ChatFullInfo`.
Also `available_reactions` was moved from `Chat` to `ChatPublicFullInfo`. `ChatFullInfo` got `available_reactions` method for convenience:

```diff
-let chat: Chat = bot.get_chat(msg.chat.id).await?;
-let availible_reactions = chat.available_reactions;
+let chat: ChatFullInfo = bot.get_chat(msg.chat.id).await?;
+let availible_reactions = chat.available_reactions();
```

`live_period` field type became `LivePeriod` everywhere instead of `u32` and it implements `Into<LivePeriod> for u32`:

```diff
-live_period: Some(1),
+live_period: Some(1.into()),
```

`mentioned_users()` method in the `ChatMemberUpdated` and `Message` structs no longer able to track mentioned users in the chat e.g. from pinned messages in it. `mentioned_users()` method in the `ChatJoinRequest` struct was removed completely as it become useless. The only way to track mentioned users again is to call `get_chat()` method and call `mentioned_users()` on the returned `ChatFullInfo` struct.

`provider_token` field in `InputMessageContentInvoice` struct and `sendInvoice` and `createInvoiceLink` methods is now optional:

```diff
bot.create_invoice_link(
    "Name",
    "Description",
    "payload",
-    "",
    "XTR",
    [LabeledPrice {
        label: "Subscription",
        amount: 100,
    }],
)
+.provider_token("provider_token")
.await?;
```

## 0.11 -> 0.12

### teloxide

The `rocksdb-storage` feature and associated items were removed. If you need to use RocksDB, you can use the [`teloxide-rocksdb`] crate.

[`teloxide-rocksdb`]: https://github.com/teloxide/teloxide-rocksdb

## 0.11 -> 0.11.3

### teloxide

We have introduced the new trait `CommandRepl` that replaces the old `commands_repl_(with_listener)` functions:

```diff
- teloxide::commands_repl(bot, answer, Command::ty())
+ Command::repl(bot, answer)
```

```diff
- teloxide::commands_repl_with_listener(bot, answer, listener, Command::ty())
+ Command::repl_with_listener(bot, answer, listener)
```

## 0.10 -> 0.11

### core

Requests can now be `.await`ed directly, without need of `.send()` or `AutoSend`.
If you previously used `AutoSend` adaptor, you can safely remove it:

```diff
-let bot = Bot::from_env().auto_send();
+let bot = Bot::from_env();
```

```diff
-async fn start(bot: AutoSend<Bot>, dialogue: MyDialogue, msg: Message) -> HandlerResult {
+async fn start(bot: Bot, dialogue: MyDialogue, msg: Message) -> HandlerResult {
```

`File`'s and `FileMeta`'s fields now don't have `file_` prefix.
If you previously accessed the fields, you'll need to change remove the prefix:

```diff
-_ = file.file_size;
+_ = file.size;
```

`Animation`, `Audio`, `Document`, `PassportFile`, `PhotoSize`, `Video`, `VideoNote` and `Voice` now contain `FileMeta` instead of its fields.
Together with rename of `FileMeta`'s fields, you'll need to change `_` to `.`:

```diff
-_ = animation.file_size;
+_ = animation.file.size;
```

Message id fields and parameters now use `MessageId` type, instead of `i32`.
You may need to change code accordingly:

```diff
-let id: i32 = message.id;
+let id: MessageId = message.id;
```
```diff
let (cid, mid): (ChatId, i32) = get_message_to_delete_from_db();
-bot.delete_message(cid, mid).await?;
+bot.delete_message(cid, MessageId(mid)).await?;
```

Note that at the same time `MessageId` is now a tuple struct.
If you've accessed its only field you'll need to change it too:

```diff
-let MessageId { message_id } = bot.copy_message(dst_chat, src_chat, mid).await?;
+let MessageId(message_id) = bot.copy_message(dst_chat, src_chat, mid).await?;
save_to_db(message_id);
```

Because of API updates `Sticker` type was refactored again.
You may need to change code accordingly.
See `Sticker` documentation for more information about the new structure.

### teloxide

You can now write `Ok(())` instead of `respond(())` at the end of closures provided to RELPs:

```diff
teloxide::repl(bot, |bot: Bot, msg: Message| async move {
    bot.send_dice(msg.chat.id).await?;
-    respond(())
+    Ok(())
})
.await;
```

This is because REPLs now require the closure to return `RequestError` instead of a generic error type, so type inference works perfectly for a return value. If you use something other than `RequestError`, you can transfer your code to `teloxide::dispatching`, which still permits a generic error type.

"Stop tokens" were refactored, the trait is now removed and the types were renamed:

```diff
-use teloxide::dispatching::stop_token::{AsyncStopToken, AsyncStopFlag};
+use teloxide::stop::{StopToken, StopFlag, mk_stop_token};

-let (token, flag): (AsyncStopToken, AsyncStopFlag) = AsyncStopToken::new_pair();
+let (token, flag): (StopToken, StopFlag) = mk_stop_token();
```

### macros

`parse_with` now accepts a Rust _path_ to a custom parser function instead of a string:

```diff
fn custom_parser(input: String) -> Result<(u8,), ParseError> {
    todo!()
}

#[derive(BotCommands)]
enum Command {
-    #[command(parse_with = "custom_parser")]
+    #[command(parse_with = custom_parser)]
    Num(u8),
}
```

`rename` now only renames a command literally; use `rename_rule` to change the case of a command:

```diff
#[derive(BotCommands)]
- #[command(rename = "lowercase", description = "These commands are supported:")]
+ #[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum Command {
    // ...
}
```

## 0.9 -> 0.10

### core

We've added some convenience functions to `InlineKeyboardButton` so it's easier to construct it. Consider using them instead of variants:
```diff
-InlineKeyboardButton::new("text", InlineKeyboardButtonKind::Url(url))
+InlineKeyboardButton::url("text", url)
```

`file_size` fields are now `u32`, you may need to update your code accordingly:

```diff
-let file_size: u64 = audio.file_size?;
+let file_size: u32 = audio.file_size;
```

Some places now use `FileMeta` instead of `File`, you may need to change types.

`Sticker` and `StickerSet` now has a `kind` field instead of `is_animated` and `is_video`:

```diff
+use teloxide::types::StickerKind::*;
-match () {
+match sticker.kind {
-    _ if sticker.is_animated => /* handle animated */,
+    Animated => /* handle animated */,
-    _ if sticker.is_video => /* handle video */,
+    Video => /* handle video */,
-    _ => /* handle normal */,
+    Webp => /* handle normal */,
}
```

### teloxide

Teloxide itself doesn't have any major API changes.
Note however that some function were deprecated:
- Instead of `dispatching::update_listeners::polling` use `polling_builder`
- Instead of `Dispatcher::setup_ctrlc_handler` use `DispatcherBuilder::enable_ctrlc_handler`

## 0.7 -> 0.8

### core

`user.id` now uses `UserId` type, `ChatId` now represents only _chat id_, not channel username, all `chat_id` function parameters now accept `Recipient` (if they allow for channel usernames).

If you used to work with chat/user ids (for example saving them to a database), you may need to change your code to account for new types. Some examples how that may look like:
```diff
-let user_id: i64 = user.id;
+let UserId(user_id) = user.id;
db.save(user_id, ...);

-let chat_id: i64 = db.get();
+let chat_id = ChatId(db.get());
bot.send_message(chat_id, "Hi!").await?;
```

`RequestError::RetryAfter` now has a field of type `Duration`, instead of `i32`.

### teloxide

The old dispatching system was removed. If you still hasn't moved to the new one, read the [0.5 -> 0.6 migration guide] for more information on this topic. Note that since the old dispatching was removed, the new dispatching system now lives in the `dispatching` module, **not** `dispatching2` module.

If you implement `UpdateListener` yourself, note that `StopToken` is now required to be `Send`.

`BotCommand` trait was renamed to `BotCommands`. `BotCommands::descriptions` not returns `CommandDescriptions` instead of `String`. To get string, you can call `.to_string()`.

`#[derive(DialogueState)]` is deprecated in favour of `teloxide::handler!`, a more flexible API for dealing with dialogues. [`examples/dialogue.rs`](https://github.com/teloxide/teloxide/blob/03521bfd3d68f6f576dcc44b5473aaa5ce9b553f/examples/dialogue.rs) shows how to use it.

[0.5 -> 0.6 migration guide]: #05---06

## 0.6 -> 0.7

### teloxide

In order to make `Dispatcher` implement `Send`, `DispatcherBuilder::{default_handler, error_handler}` now accept handlers that implements `Send + Sync`. If you used `!Send` or `!Sync` handlers here, you may need to change that.

## 0.5 -> 0.6

### core

 - `InputFile` now can't be created like `InputFile::Url(url)` or matched on, use constructors like `InputFile::url`, `InputFile::file`, etc.
 - `RequestError` and `DownloadError` error variants were slightly renamed
- `ChatPermissions` is now bitflags.

### teloxide

v0.6 of teloxide introduces a new dispatching model based on the [chain of responsibility pattern]. To use it, you need to replace `prelude` with `prelude2` and `dispatching` with `dispatching2`. Instead of using old REPLs, you should now use `teloxide::repls2`.

The whole design is different from the previous one based on Tokio streams. In this section, we are only to address the most common usage scenarios.

First of all, now there are no streams. Instead of using streams, you use [`dptree`], which is a more suitable alternative for our purposes. Thus, if you previously used `Dispatcher::messages_handler`, now you should use `Update::filter_message()`, and so on.

Secondly, `Dispatcher` has been split into two separate abstractions: `DispatcherBuilder` and `Dispatcher`. The calling sequence is simple: you call `Dispatcher::builder(bot, handler)`, set up your stuff, and then call `.build()` to obtain `Dispatcher`. Later, you can `.setup_ctrlc_handler()` on it and finally `.dispatch()` (or `.dispatch_with_listener()`).

Lastly, the dialogue management system has been greatly simplified. Just compare the [new `examples/dialogue.rs`](https://github.com/teloxide/teloxide/blob/25f863402d4f377f573ce2ba394f5b768ee8052e/examples/dialogue.rs) with the [old one](https://github.com/teloxide/teloxide/tree/2a6067fe94773a0015627a6aaa1930b8f88b6da0/examples/dialogue_bot/src) to see the difference. Now you don't need `TransitionIn`, `TransitionOut`, `#[teloxide(subtransition)]`, etc. All you need is to derive `DialogueState` for your FSM enumeration, call `.enter_dialogue()` and write handlers for each of a dialogue's states. Instead of supplying dependencies in the `aux` parameter of `Transition::react`, you can just call `.dependencies()` while setting up the dispatcher and all the dependencies will be passed to your handler functions as parameters.

For more information, please look at the appropriate documentation pages and the [updated examples](https://github.com/teloxide/teloxide/tree/master/examples). Note that, in one of the upcoming releases, the old dispatching model will be removed, so we highly encourage you to migrate your bots to the new one.

Thanks for using teloxide!

[chain of responsibility pattern]: https://en.wikipedia.org/wiki/Chain-of-responsibility_pattern
[`dptree`]: https://github.com/p0lunin/dptree

## 0.4 -> 0.5

### core

#### Field type changes

Types of some fields were changed to be more accurate. 
If you used them, you may need to change types in your code too.

Example:
```diff
let ps: PhotoSize = /* ... */;
-let w: i32 = ps.width;
+let w: u32 = ps.width;
```

List of changed types:
- `PhotoSoze::width`: `i32` -> `u32`
- `PhotoSoze::height`: `i32` -> `u32`
- `Restricted::until_date`: `i32` -> `DateTime<Utc>`
- `Kicked::until_date` (`Banned::until_date`): `i32` -> `DateTime<Utc>`
- `PublicChatSupergroup::slow_mode_delay`: `Option<i32>` -> `Option<u32>`
- `User::id`: `i32` -> `i64` (note: all methods which are accepting `user_id` were changed too)


#### Method output types

In teloxide `v0.4` (core `v0.2`) some API methods had wrong return types.
This made them practically unusable as they've always returned parsing error.
On the off-chance you were using the methods, you may need to adjust types in your code.

List of changed return types:
- `get_chat_administrators`: `ChatMember` -> `Vec<ChatMember>`
- `send_chat_action`: `Message` -> `True`
- `leave_chat`: `String` -> `True`
- `pin_chat_message`: `String` -> `True`
- `set_chat_description`: `String` -> `True`
- `set_chat_photo`: `String` -> `True`
- `set_chat_title`: `String` -> `True`
- `unpin_all_chat_messages`: `String` -> `True`
- `unpin_chat_message`: `String` -> `True`


#### Method parameter types

Some API methods accept different types now. 
If you've used changed parameters, you need to adjust code for new types.

Examples:
```diff
let bot = Bot::new("TOKEN").auto_send();

-bot.set_webhook("url").await?;
+bot.set_webhook(Url::parse("url").unwrap()).await?;

let link = bot
    .create_chat_invite_link(chat_id)
-    .expire_date(timestamp)
# Note: this is not the only way to create `DateTime`. Refer to `chrono` docs for more.
+    .expire_date(DateTime::<Utc>::from_utc(
+        NaiveDateTime::from_timestamp(timestamp, 0), Utc)
+    )
    .await?;
```

See also: [teloxide examples fixes](https://github.com/teloxide/teloxide/pull/408/files/369e43aa7ed1b192d326e6bdfe76f3560001353f..18f88cc034e97fd437c48930728c1d5d2da7a14d).

List of changed required params:
- `SetWebhook::url`: `String` -> `Url`

List of changed optional params:
- `AnswerCallbackQuery::url`: `String` -> `Url`
- `SendInvoice::photo_url`: `String` -> `Url`
- `CreateChatInviteLink::expire_date`: `i64` -> `DateTime<Utc>` 
- `EditChatInviteLink::expire_date`: `i64` -> `DateTime<Utc>` 
- `KickChatMember::until_date`: `u64` -> `DateTime<Utc>` 
- `RestrictChatMember::until_date`: `u64` -> `DateTime<Utc>` 
- `SendPoll::close_date`: `u64` -> `DateTime<Utc>` 


#### Renamed items

Some items (fields, variants, types, methods) were renamed.
If you used them, you should start using new names.

Example:
```diff
-bot.send_chat_action(chat, ChatAction::RecordAudio).await?;
+bot.send_chat_action(chat, ChatAction::RecordVoice).await?;

-if chat_member.is_kicked() {
+if chat_member.is_banned() {
    /* ... */
}
```

List of renamed items:
- `ChatAction::RecordAudio` -> `RecordVoice`
- `ChatAction::UploadAudio` -> `UploadVoice`
- `ChatMemberKind::Creator` -> `Owner`
- `ChatMemberKind::Kicked` -> `Banned`
- `Creator` -> `Owner`
- `Kicked` -> `Banned`
- `ChatMemberKind::is_Creator` -> `is_owner` *
- `ChatMemberKind::is_kicked` -> `is_banned` *
- `ChatMemberStatus::Creator` -> `Owner`
- `ChatMemberStatus::Kicked` -> `Banned`
- `kick_chat_member` -> `ban_chat_member` *
- `get_chat_members_count` -> `get_chat_member_count` *

\* Old methods are still accessible, but deprecated


#### Added `impl Clone` for {`CacheMe`, `DefaultParseMode`, `Throttle`}

Previously said bot adaptors were lacking `Clone` implementation. 
To work around this issue it was proposed to wrap bot in `Arc`.
Now it's not required, so you can remove the `Arc`:

```diff
let bot = Bot::new(token).parse_mode(ParseMode::MarkdownV2);
-let bot = Arc::new(bot);
```


### teloxide

#### Mutable reference for dispatching

`Dispatcher::dispatch` and `Dispatcher::dispatch_with_listener` now require mutable (unique) reference to self.
If you've used variable to store `Dispatcher`, you need to make it mutable:

```diff
-let dp = Dispatcher::new();
+let mut dp = Dispatcher::new();
/* ... */
dp.dispatch();
```


#### Listener refactor

`UpdateListener` trait was refactored.
If you've used `polling`/`polling_default` provided by teloxide, no changes are required.
If, however, you've used or implemented `UpdateListener` directly or used a `Stream` as a listener, 
then you need to refactor your code too.

See also: [teloxide examples fixes](https://github.com/teloxide/teloxide/pull/385/files/8785b8263cb4caebf212e2a66a19f73e653eb060..c378d6ef4e524da96718beec6f989e8ac51d1531).


#### `polling_default`

`polling_default` is now async, but removes webhook.

Example fix:
```diff
-let listener = polling_default(bot);
+let listener = polling_default(bot).await;
```
