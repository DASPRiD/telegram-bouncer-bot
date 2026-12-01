use std::env;
use std::error::Error;
use std::ops::Add;
use std::path::PathBuf;
use std::slice;
use std::str::FromStr;
use std::sync::{Arc, OnceLock};

use crate::countersign::Countersign;
use crate::pin_history::PinHistory;
use crate::review::{Review, ReviewAction};
use chrono::{TimeDelta, Utc};
use envconfig::Envconfig;
use i18n_embed::LanguageLoader;
use i18n_embed::fluent::{FluentLanguageLoader, NegotiationStrategy, fluent_language_loader};
use i18n_embed::unic_langid::{LanguageIdentifier, LanguageIdentifierError};
use i18n_embed_fl::fl;
use log::{error, info, warn};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use structured_logger::Builder;
use structured_logger::async_json::new_writer;
use teloxide::dispatching::dialogue::serializer::Json;
use teloxide::dispatching::dialogue::{ErasedStorage, SqliteStorage, Storage};
use teloxide::types::{MaybeInaccessibleMessage, MessageId, ParseMode, User};
use teloxide::utils::markdown::escape;
use teloxide::{
    ApiError, RequestError,
    dispatching::{UpdateHandler, dialogue, dialogue::InMemStorage},
    prelude::*,
    types::{InlineKeyboardButton, InlineKeyboardMarkup},
    utils::command::BotCommands,
};

mod countersign;
mod pin_history;
mod review;

type JoinDialogue = Dialogue<State, ErasedStorage<State>>;
type JoinStorage = Arc<ErasedStorage<State>>;
type HandlerResult = Result<(), Box<dyn Error + Send + Sync>>;

#[derive(Envconfig)]
pub struct Config {
    #[envconfig(from = "PRIMARY_CHAT_ID")]
    pub primary_chat_id: i64,

    #[envconfig(from = "MODERATOR_CHAT_ID")]
    pub moderator_chat_id: i64,

    #[envconfig(from = "CHANNEL_ID")]
    pub channel_id: Option<i64>,

    #[envconfig(from = "STORAGE_PATH")]
    pub storage_path: Option<PathBuf>,

    #[envconfig(from = "MAX_PINNED_CHANNEL_POSTS")]
    pub max_pinned_channel_posts: Option<usize>,

    #[envconfig(from = "SUPPORTED_LANGUAGES")]
    pub supported_languages: Option<SupportedLanguages>,
}

/// Languages the bot replies in, as configured by the operator.
///
/// Parsed from a comma separated list of language identifiers. The fallback language is always
/// supported and does not have to be listed.
#[derive(Clone, Debug)]
pub struct SupportedLanguages(Vec<LanguageIdentifier>);

impl FromStr for SupportedLanguages {
    type Err = LanguageIdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split(',')
            .map(str::trim)
            .filter(|language| !language.is_empty())
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }
}

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "These commands are supported:"
)]
enum Command {
    #[command(description = "display help")]
    Help,
    #[command(description = "display privacy policy")]
    Privacy,
    #[command(description = "request a join link")]
    Start,
    #[command(description = "cancel join request")]
    Cancel,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub enum State {
    #[default]
    Start,
    ReceiveReason,
    AwaitApproval {
        message_id: MessageId,
    },
    Blocked,
}

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

static LANGUAGE_LOADER: OnceLock<FluentLanguageLoader> = OnceLock::new();

/// Returns the language loader initialized during startup.
///
/// Panics when called before [`init_language_loader`].
fn language_loader() -> &'static FluentLanguageLoader {
    LANGUAGE_LOADER
        .get()
        .expect("Language loader has not been initialized")
}

/// Loads the configured languages and makes them available via [`language_loader`].
///
/// Without a configuration all embedded languages are loaded. Otherwise only the configured ones
/// are, together with the fallback language, which unmatched locales negotiate down to.
fn init_language_loader(supported_languages: Option<&SupportedLanguages>) {
    let loader: FluentLanguageLoader = fluent_language_loader!();

    let available_languages = loader
        .available_languages(&Localizations)
        .expect("Error while listing available languages");

    let languages = match supported_languages {
        Some(supported_languages) => {
            let mut languages = vec![loader.fallback_language().clone()];

            for language in &supported_languages.0 {
                assert!(
                    available_languages.contains(language),
                    "Unsupported language '{language}' in SUPPORTED_LANGUAGES, available languages: {}",
                    available_languages
                        .iter()
                        .map(LanguageIdentifier::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                );

                if !languages.contains(language) {
                    languages.push(language.clone());
                }
            }

            languages
        }
        None => available_languages,
    };

    loader
        .load_languages(&Localizations, &languages)
        .expect("Error while loading languages");

    LANGUAGE_LOADER
        .set(loader)
        .unwrap_or_else(|_| panic!("Language loader has already been initialized"));
}

#[tokio::main]
async fn main() {
    if env::var("ENABLE_STRUCTURED_LOG").is_ok() {
        Builder::with_level(&env::var("RUST_LOG").unwrap_or("error".to_string()))
            .with_target_writer("*", new_writer(tokio::io::stdout()))
            .init();
    } else {
        env_logger::init();
    }

    let bot = Bot::from_env();

    let config = Config::init_from_env().unwrap();
    init_language_loader(config.supported_languages.as_ref());

    let storage: JoinStorage = if let Some(storage_path) = config.storage_path.clone() {
        SqliteStorage::open(
            storage_path.join("dialogues.sqlite").to_str().unwrap(),
            Json,
        )
        .await
        .unwrap()
        .erase()
    } else {
        InMemStorage::new().erase()
    };

    let countersign = Countersign::new();

    let pin_history = match config.max_pinned_channel_posts {
        Some(max) => {
            let storage_path = config
                .storage_path
                .as_deref()
                .expect("MAX_PINNED_CHANNEL_POSTS requires STORAGE_PATH to be set");
            PinHistory::load(storage_path, max).expect("failed to load pin history")
        }
        None => PinHistory::disabled(),
    };

    info!("bot started");

    Dispatcher::builder(bot, schema())
        .dependencies(dptree::deps![
            storage,
            Arc::new(config),
            Arc::new(countersign),
            Arc::new(pin_history)
        ])
        .default_handler(|_| async move {
            // We ignore any update we don't know
        })
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

fn schema() -> UpdateHandler<Box<dyn Error + Send + Sync + 'static>> {
    use dptree::case;

    let command_handler = teloxide::filter_command::<Command, _>()
        .branch(case![Command::Start].endpoint(start))
        .branch(case![Command::Help].endpoint(help))
        .branch(case![Command::Cancel].endpoint(cancel))
        .branch(case![Command::Privacy].endpoint(privacy));

    let message_handler = Update::filter_message()
        .branch(case![State::Blocked].endpoint(blocked))
        .branch(command_handler)
        .branch(case![State::ReceiveReason].endpoint(receive_reason))
        .branch(case![State::AwaitApproval { message_id }].endpoint(await_approval));

    let callback_query_handler = Update::filter_callback_query().endpoint(review);
    let channel_post_handler = Update::filter_channel_post().endpoint(forward_channel_post);

    dialogue::enter::<Update, ErasedStorage<State>, State, _>()
        .branch(message_handler)
        .branch(callback_query_handler)
        .branch(channel_post_handler)
}

async fn forward_channel_post(
    bot: Bot,
    msg: Message,
    config: Arc<Config>,
    pin_history: Arc<PinHistory>,
) -> HandlerResult {
    let channel_id = match config.channel_id {
        Some(channel_id) => ChatId(channel_id),
        None => return Ok(()),
    };

    if msg.chat.id != channel_id {
        return Ok(());
    }

    let primary_chat_id = ChatId(config.primary_chat_id);
    let result = bot
        .forward_message(primary_chat_id, channel_id, msg.id)
        .await?;
    bot.pin_chat_message(primary_chat_id, result.id).await?;

    for evicted in pin_history.push(result.id).await {
        if let Err(err) = bot
            .unpin_chat_message(primary_chat_id)
            .message_id(evicted)
            .await
        {
            warn!("failed to unpin message {}: {err}", evicted.0);
        }
    }

    Ok(())
}

fn locale_from_message(msg: &Message) -> LanguageIdentifier {
    match msg.from.as_ref() {
        Some(user) => user.language_code.clone().unwrap_or("en".to_string()),
        None => "en".to_string(),
    }
    .parse()
    .unwrap_or_else(|_| "en".to_string().parse().unwrap())
}

fn loader_from_message(msg: &Message) -> FluentLanguageLoader {
    language_loader()
        .select_languages_negotiate(&[locale_from_message(msg)], NegotiationStrategy::Filtering)
}

async fn blocked(bot: Bot, _dialogue: JoinDialogue, msg: Message) -> HandlerResult {
    if !msg.chat.is_private() {
        return Ok(());
    }

    let loader = loader_from_message(&msg);
    bot.send_message(msg.chat.id, fl!(loader, "blocked"))
        .await?;
    Ok(())
}

async fn start(
    bot: Bot,
    dialogue: JoinDialogue,
    config: Arc<Config>,
    msg: Message,
) -> HandlerResult {
    if !msg.chat.is_private() {
        return Ok(());
    }

    let Some(from) = msg.from.as_ref() else {
        return Ok(());
    };

    let loader = loader_from_message(&msg);

    if let Some(State::AwaitApproval { .. }) = dialogue.get().await? {
        bot.send_message(msg.chat.id, fl!(loader, "under-review"))
            .await?;
        return Ok(());
    }

    let is_present = match bot
        .get_chat_member(ChatId(config.primary_chat_id), from.id)
        .await
    {
        Ok(chat_member) => chat_member.is_present(),
        Err(RequestError::Api(ApiError::UserNotFound)) => false,
        Err(error) => return Err(error.into()),
    };

    if is_present {
        bot.send_message(msg.chat.id, fl!(loader, "present-member"))
            .await?;
        return Ok(());
    }

    bot.send_message(msg.chat.id, fl!(loader, "reason-prompt"))
        .await?;
    dialogue.update(State::ReceiveReason).await?;
    Ok(())
}

async fn help(bot: Bot, msg: Message) -> HandlerResult {
    if !msg.chat.is_private() {
        return Ok(());
    }

    bot.send_message(msg.chat.id, Command::descriptions().to_string())
        .await?;
    Ok(())
}

async fn cancel(
    bot: Bot,
    dialogue: JoinDialogue,
    msg: Message,
    config: Arc<Config>,
) -> HandlerResult {
    if !msg.chat.is_private() {
        return Ok(());
    }

    if let Some(State::AwaitApproval { message_id }) = dialogue.get().await? {
        bot.delete_message(ChatId(config.moderator_chat_id), message_id)
            .await?;
    }

    let loader = loader_from_message(&msg);
    bot.send_message(msg.chat.id, fl!(loader, "cancelling-join-request"))
        .await?;
    dialogue.exit().await?;
    Ok(())
}

async fn privacy(bot: Bot, msg: Message) -> HandlerResult {
    let loader = loader_from_message(&msg);
    bot.send_message(msg.chat.id, fl!(loader, "privacy-policy"))
        .await?;
    Ok(())
}

async fn await_approval(bot: Bot, msg: Message) -> HandlerResult {
    let loader = loader_from_message(&msg);
    bot.send_message(msg.chat.id, fl!(loader, "under-review"))
        .await?;
    Ok(())
}

fn get_markdown_display_name(user: &User) -> String {
    let mut full_name = user.first_name.clone();

    if let Some(last_name) = user.last_name.clone() {
        full_name.push(' ');
        full_name.push_str(&last_name);
    }

    let mut display_name = format!("[{}](tg://user?id={})", escape(&full_name), user.id);

    if let Some(username) = user.username.clone() {
        display_name.push_str(&escape(&format!(" (@{})", username)));
    }

    display_name
}

fn get_plaintext_display_name(user: &User) -> String {
    let mut display_name = user.first_name.clone();

    if let Some(last_name) = user.last_name.clone() {
        display_name.push(' ');
        display_name.push_str(&last_name);
    }

    if let Some(username) = user.username.clone() {
        display_name.push_str(&format!(" (@{})", username));
    }

    display_name
}

/// Reports whether the user is banned from the primary chat.
///
/// A user unknown to the chat counts as not banned.
async fn is_banned_from_primary_chat(
    bot: &Bot,
    config: &Config,
    user_id: UserId,
) -> Result<bool, RequestError> {
    match bot
        .get_chat_member(ChatId(config.primary_chat_id), user_id)
        .await
    {
        Ok(chat_member) => Ok(chat_member.is_banned()),
        Err(RequestError::Api(ApiError::UserNotFound)) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Reports whether the user's privacy settings strip `tg://user?id=` mentions
/// of them outside of chats they are a member of.
///
/// A failed lookup counts as unrestricted, as the result only drives a hint in
/// the moderator message.
async fn has_private_forwards(bot: &Bot, user_id: UserId) -> bool {
    match bot.get_chat(ChatId::from(user_id)).await {
        Ok(chat) => chat.has_private_forwards(),
        Err(error) => {
            warn!(error:err; "Failed to look up forward privacy");
            false
        }
    }
}

async fn receive_reason(
    bot: Bot,
    dialogue: JoinDialogue,
    msg: Message,
    config: Arc<Config>,
    countersign: Arc<Countersign>,
) -> HandlerResult {
    let locale = locale_from_message(&msg);
    let loader =
        language_loader().select_languages_negotiate(&[&locale], NegotiationStrategy::Filtering);

    let reason = match msg.text() {
        Some(text) => text.to_owned(),
        None => {
            bot.send_message(msg.chat.id, fl!(loader, "reason-missing"))
                .await?;
            return Ok(());
        }
    };

    let user = match msg.from.as_ref() {
        Some(user) => user,
        None => return Ok(()),
    };

    let is_banned = is_banned_from_primary_chat(&bot, &config, user.id).await?;
    let is_known_scammer = countersign.is_known_scammer(user.id).await;
    let mention_unlinkable = user.username.is_none() && has_private_forwards(&bot, user.id).await;

    let keyboard: Vec<Vec<InlineKeyboardButton>> = vec![
        vec![
            if is_banned {
                InlineKeyboardButton::callback(
                    "Unban & Approve",
                    Review::new(
                        ReviewAction::UnbanAndApprove,
                        msg.chat.id,
                        user.id,
                        locale.clone(),
                    ),
                )
            } else {
                InlineKeyboardButton::callback(
                    "Approve",
                    Review::new(ReviewAction::Approve, msg.chat.id, user.id, locale.clone()),
                )
            },
            InlineKeyboardButton::callback(
                "Deny",
                Review::new(ReviewAction::Deny, msg.chat.id, user.id, locale.clone()),
            ),
        ],
        vec![
            InlineKeyboardButton::callback(
                "Block",
                Review::new(ReviewAction::Block, msg.chat.id, user.id, locale.clone()),
            ),
            InlineKeyboardButton::callback(
                "Request contact",
                Review::new(ReviewAction::RequestContact, msg.chat.id, user.id, locale),
            ),
        ],
    ];
    let keyboard_markup = InlineKeyboardMarkup::new(keyboard);

    let moderator_message = bot
        .send_message(
            ChatId(config.moderator_chat_id),
            format!(
                "{}{}{} would like to join for the following reason:\n\n{}{}",
                get_markdown_display_name(user),
                if is_banned { " *\\[__BANNED__\\]*" } else { "" },
                if is_known_scammer {
                    " *\\[__KNOWN SCAMMER__\\]*"
                } else {
                    ""
                },
                escape(reason.trim()),
                if mention_unlinkable {
                    "\n\n_Name shown without a link: this user's privacy settings don't allow it\\._"
                } else {
                    ""
                },
            ),
        )
        .parse_mode(ParseMode::MarkdownV2)
        .reply_markup(keyboard_markup)
        .await?;

    bot.send_message(msg.chat.id, fl!(loader, "reason-received"))
        .await?;
    dialogue
        .update(State::AwaitApproval {
            message_id: moderator_message.id,
        })
        .await?;

    info!(user:debug; "Join reason received");

    Ok(())
}

async fn update_review_message(
    bot: Bot,
    message: Message,
    chat_id: ChatId,
    action: ReviewAction,
    reviewer: &User,
    keyboard_markup: Option<InlineKeyboardMarkup>,
    send_result: SendResult,
) -> HandlerResult {
    let mut text = match message.text() {
        Some(text) => text.to_string(),
        None => return Ok(()),
    };

    let entities = match message.entities() {
        Some(entities) => entities.to_vec(),
        None => return Ok(()),
    };

    text.push_str(&format!(
        "\n\n{} by {}",
        match action {
            ReviewAction::Approve => "Approved",
            ReviewAction::UnbanAndApprove => "Unbanned & Approved",
            ReviewAction::Deny => "Denied",
            ReviewAction::Block => "Blocked",
            ReviewAction::Unblock => "Unblocked",
            ReviewAction::RequestContact => "Contact requested",
        },
        get_plaintext_display_name(reviewer),
    ));

    match send_result {
        SendResult::Sent => {}
        SendResult::BotBlocked => text.push_str("\n\nUser has blocked this bot"),
        SendResult::UserDeactivated => text.push_str("\n\nUser has a deactivated account"),
    }

    let mut edit_message = bot
        .edit_message_text(chat_id, message.id, &text)
        .entities(entities);

    if matches!(send_result, SendResult::Sent)
        && let Some(keyboard_markup) = keyboard_markup
    {
        edit_message = edit_message.reply_markup(keyboard_markup);
    }

    edit_message.await?;

    Ok(())
}

enum SendResult {
    Sent,
    BotBlocked,
    UserDeactivated,
}

fn check_send_result(result: Result<Message, RequestError>) -> Result<SendResult, RequestError> {
    match result {
        Ok(_) => Ok(SendResult::Sent),
        Err(RequestError::Api(ApiError::BotBlocked)) => Ok(SendResult::BotBlocked),
        Err(RequestError::Api(ApiError::UserDeactivated)) => Ok(SendResult::UserDeactivated),
        Err(error) => Err(error),
    }
}

async fn review(
    bot: Bot,
    query: CallbackQuery,
    storage: JoinStorage,
    config: Arc<Config>,
) -> HandlerResult {
    let data = match query.data {
        Some(data) => data,
        None => return Ok(()),
    };

    let review: Review = match data.try_into() {
        Ok(review) => review,
        Err(error) => {
            error!(error:err; "Failed to parse review");
            return Ok(());
        }
    };

    let message = match query.message {
        Some(message) => message,
        None => {
            error!("Review has no message attached");
            return Ok(());
        }
    };

    info!(review:debug; "Received review");
    bot.answer_callback_query(query.id).await?;

    let loader = language_loader().select_languages_negotiate(
        slice::from_ref(&review.locale),
        NegotiationStrategy::Filtering,
    );

    let mut keyboard_markup = None;
    let send_result;

    match review.action {
        ReviewAction::Approve | ReviewAction::UnbanAndApprove => {
            if let ReviewAction::UnbanAndApprove = review.action {
                bot.unban_chat_member(ChatId(config.primary_chat_id), review.user_id)
                    .only_if_banned(true)
                    .await?;
            }

            let invite_link = bot
                .create_chat_invite_link(ChatId(config.primary_chat_id))
                .expire_date(Utc::now().add(TimeDelta::hours(24)))
                .member_limit(1)
                .await?;

            send_result = check_send_result(
                bot.send_message(
                    review.chat_id,
                    fl!(loader, "request-approved", link = invite_link.invite_link),
                )
                .await,
            )?;

            let _ = storage.remove_dialogue(review.chat_id).await;
        }
        ReviewAction::Deny => {
            send_result = check_send_result(
                bot.send_message(review.chat_id, fl!(loader, "request-denied"))
                    .await,
            )?;

            let _ = storage.remove_dialogue(review.chat_id).await;
        }
        ReviewAction::Block => {
            let _ = storage
                .update_dialogue(review.chat_id, State::Blocked)
                .await;

            send_result = check_send_result(
                bot.send_message(review.chat_id, fl!(loader, "blocked"))
                    .await,
            )?;

            let keyboard: Vec<Vec<InlineKeyboardButton>> =
                vec![vec![InlineKeyboardButton::callback(
                    "Unblock",
                    Review::new(
                        ReviewAction::Unblock,
                        review.chat_id,
                        review.user_id,
                        review.locale,
                    ),
                )]];
            keyboard_markup = Some(InlineKeyboardMarkup::new(keyboard));
        }
        ReviewAction::Unblock => {
            let _ = storage.remove_dialogue(review.chat_id).await;

            send_result = check_send_result(
                bot.send_message(review.chat_id, fl!(loader, "unblocked"))
                    .await,
            )?;
        }
        ReviewAction::RequestContact => {
            send_result = check_send_result(
                bot.send_message(
                    review.chat_id,
                    fl!(
                        loader,
                        "contact-requested",
                        moderator = get_markdown_display_name(&query.from)
                    ),
                )
                .parse_mode(ParseMode::MarkdownV2)
                .await,
            )?;

            let is_banned = is_banned_from_primary_chat(&bot, &config, review.user_id).await?;

            let keyboard: Vec<Vec<InlineKeyboardButton>> = vec![
                vec![
                    if is_banned {
                        InlineKeyboardButton::callback(
                            "Unban & Approve",
                            Review::new(
                                ReviewAction::UnbanAndApprove,
                                review.chat_id,
                                review.user_id,
                                review.locale.clone(),
                            ),
                        )
                    } else {
                        InlineKeyboardButton::callback(
                            "Approve",
                            Review::new(
                                ReviewAction::Approve,
                                review.chat_id,
                                review.user_id,
                                review.locale.clone(),
                            ),
                        )
                    },
                    InlineKeyboardButton::callback(
                        "Deny",
                        Review::new(
                            ReviewAction::Deny,
                            review.chat_id,
                            review.user_id,
                            review.locale.clone(),
                        ),
                    ),
                ],
                vec![InlineKeyboardButton::callback(
                    "Block",
                    Review::new(
                        ReviewAction::Block,
                        review.chat_id,
                        review.user_id,
                        review.locale,
                    ),
                )],
            ];
            keyboard_markup = Some(InlineKeyboardMarkup::new(keyboard));
        }
    }

    let message = match message {
        MaybeInaccessibleMessage::Regular(message) => *message,
        _ => {
            warn!("message is inaccessible, skipping update");
            return Ok(());
        }
    };

    update_review_message(
        bot,
        message,
        ChatId(config.moderator_chat_id),
        review.action,
        &query.from,
        keyboard_markup,
        send_result,
    )
    .await?;

    Ok(())
}
