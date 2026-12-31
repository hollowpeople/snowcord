mod api;
mod bridge;
mod components;
mod crash_guard;
mod patches;
mod plugin_api;
mod plugins;
#[cfg(windows)]
mod proxy;
mod sqlite;
#[cfg(windows)]
mod taskbar_icon;
mod utils;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::sync::Mutex;
#[cfg(unix)]
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::utils::image::Image;

const SAVED_ANSWERS_MAX: u64 = 4 << 20;
const STALE_ANSWERS: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 60 * 60);
const SAVE_ANSWERS_AFTER: [std::time::Duration; 3] = [
    std::time::Duration::ZERO,
    std::time::Duration::from_secs(15),
    std::time::Duration::from_secs(120),
];

fn restore_answers(host: &Image) -> Result<(PathBuf, String), String> {
    let build = host
        .build()
        .map_err(|uncached| format!("locate cache: off, {uncached}"))?;
    let path = home().join("cache").join(format!("locate-{build}.bin"));
    let saved = std::fs::File::open(&path).and_then(|file| {
        let mut saved = Vec::new();
        file.take(SAVED_ANSWERS_MAX + 1).read_to_end(&mut saved)?;
        Ok((saved.len() as u64 <= SAVED_ANSWERS_MAX).then_some(saved))
    });
    let status = match saved {
        Ok(Some(saved)) => match host.restore(&saved) {
            Ok(count) => format!("locate cache: {count} answers restored"),
            Err(_) => "locate cache: saved answers are malformed, ignored".to_owned(),
        },
        Ok(None) => "locate cache: saved answers are too large, ignored".to_owned(),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            "locate cache: nothing saved for this build yet".to_owned()
        }
        Err(err) => format!("locate cache: could not read {}: {err}", path.display()),
    };
    Ok((path, status))
}

fn write_locator_cache(path: &Path, dir: &Path, saved: &[u8]) -> std::io::Result<()> {
    let staged = path.with_extension(format!("{}.new", std::process::id()));
    let written = std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(&staged, saved))
        .and_then(|()| std::fs::rename(&staged, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&staged);
    }
    written
}

fn save_answers(host: &Image, path: &Path) -> Option<String> {
    let saved = host.snapshot()?;
    let dir = path.parent()?;
    if let Err(err) = write_locator_cache(path, dir, &saved) {
        host.unsaved();
        return Some(format!("locate cache: could not save {}: {err}", path.display()));
    }
    for other in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = other.file_name();
        let name = name.to_string_lossy();
        let stale = other
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > STALE_ANSWERS);
        if stale && name.starts_with("locate-") && name.ends_with(".bin") && other.path() != path {
            let _ = std::fs::remove_file(other.path());
        }
    }
    Some(format!("locate cache: saved {} bytes for the next launch", saved.len()))
}

#[cfg(windows)]
static ACTIVE_ANSWERS_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

#[cfg(windows)]
struct ActiveAnswers;

#[cfg(windows)]
impl ActiveAnswers {
    fn new(path: &Path) -> Self {
        *ACTIVE_ANSWERS_PATH.lock().unwrap_or_else(|err| err.into_inner()) = Some(path.to_owned());
        Self
    }
}

#[cfg(windows)]
impl Drop for ActiveAnswers {
    fn drop(&mut self) {
        *ACTIVE_ANSWERS_PATH.lock().unwrap_or_else(|err| err.into_inner()) = None;
    }
}

#[cfg(windows)]
fn save_active_answers(host: &Image) -> Option<String> {
    // The startup worker owns the restored index while this path is registered.
    // Hold the lock through the write so two snapshots cannot share a staging file.
    let active = ACTIVE_ANSWERS_PATH.lock().unwrap_or_else(|err| err.into_inner());
    save_answers(host, active.as_deref()?)
}

fn on_attach() {
    let attach_started = Instant::now();
    let mut attach_steps = Vec::new();
    let mut last = attach_started;
    let mut checkpoint = |name| {
        let now = Instant::now();
        attach_steps.push((name, now.duration_since(last)));
        last = now;
    };
    crash_guard::start();
    let host = Image::host();
    if let Some(build) = host.as_ref().and_then(|image| image.build().ok())
        && let Some((_, id)) = build.split_once('-')
    {
        let _ = plugins::natives::PHOENIX_BUILD.set(id.to_owned());
    }
    let answers = host.as_ref().map(restore_answers);
    plugins::register_native();
    checkpoint("image and cache");
    let mut status = vec![
        host.as_ref()
            .map_or_else(|| "gate: host image not found".to_owned(), patches::gate::open),
        host.as_ref().map_or_else(
            || "app access: host image not found".to_owned(),
            patches::app_access::open,
        ),
    ];
    status.extend(answers.iter().map(|answers| match answers {
        Ok((_, restored)) => restored.clone(),
        Err(off) => off.clone(),
    }));
    checkpoint("gate");
    status.extend(host.as_ref().map(bridge::patch_builtins).unwrap_or_default());
    checkpoint("declared plugin patches");
    #[cfg(any(windows, all(target_os = "macos", target_arch = "aarch64")))]
    if plugins::devtools::PLUGIN.enabled() {
        status.push(host.as_ref().map_or_else(
            || "devtools: host image not found".to_owned(),
            plugins::devtools::enable,
        ));
    }
    status.push(
        host.as_ref()
            .map_or_else(|| "gateway: host image not found".to_owned(), patches::gateway::install),
    );
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    status.push(
        host.as_ref()
            .map_or_else(|| "rest: host image not found".to_owned(), api::rest::install),
    );
    #[cfg(any(windows, target_os = "macos"))]
    status.push(
        host.as_ref()
            .map_or_else(|| "typing: host image not found".to_owned(), patches::typing::install),
    );
    #[cfg(any(windows, target_os = "macos"))]
    status.push(host.as_ref().map_or_else(
        || "notifications: host image not found".to_owned(),
        crate::plugin_api::notifications::install,
    ));
    #[cfg(target_os = "linux")]
    status.push(host.as_ref().map_or_else(
        || "app tasks: host image not found".to_owned(),
        crate::plugin_api::notifications::install_app_tasks,
    ));
    status.push(host.as_ref().map_or_else(
        || "context_menu: host image not found".to_owned(),
        crate::plugin_api::context_menu::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "commands: host image not found".to_owned(),
        crate::plugin_api::commands::picker::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "badges: host image not found".to_owned(),
        crate::plugin_api::badges::row::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "banner: host image not found".to_owned(),
        crate::plugin_api::notices::banner::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "chat_bar: host image not found".to_owned(),
        crate::plugin_api::chat_buttons::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "expression_picker: host image not found".to_owned(),
        components::expression_picker::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "header_bar: host image not found".to_owned(),
        crate::plugin_api::header_bar::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "title bar: host image not found".to_owned(),
        crate::plugin_api::header_bar::title_bar::install,
    ));
    #[cfg(all(windows, target_arch = "x86_64"))]
    if let Some(image) = host.as_ref() {
        status.push(patches::middle_click_tweaks::install_keyboard(image));
    }
    status.push(host.as_ref().map_or_else(
        || "user_area: host image not found".to_owned(),
        crate::plugin_api::user_area::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "message_popover: host image not found".to_owned(),
        crate::plugin_api::message_popover::install,
    ));
    if let Some(image) = host.as_ref() {
        patches::always_expand_roles::find(image);
    }
    // Before nickname_icons, which hooks the profile card that this reads.
    status.push(host.as_ref().map_or_else(
        || "profile_sections: host image not found".to_owned(),
        crate::plugin_api::profile_sections::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "nickname_icons: host image not found".to_owned(),
        crate::plugin_api::nickname_icons::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "server_list: host image not found".to_owned(),
        crate::plugin_api::server_list::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "member_list: host image not found".to_owned(),
        crate::plugin_api::member_list_decorators::header::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "message_row: host image not found".to_owned(),
        crate::plugin_api::message_decorations::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "TypingTweaks: host image not found".to_owned(),
        crate::plugin_api::typing_tweaks::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "theme_engine: host image not found".to_owned(),
        components::theme_engine::install,
    ));
    checkpoint("core feature hooks");
    if let Some(host) = &host {
        let role_click = patches::locate::RoleClickLookup::default();
        #[cfg(windows)]
        {
            status.push(patches::text_gamma::install(host));
            checkpoint("text_gamma");
        }
        {
            status.push(patches::disable_call_idle::install(host));
            checkpoint("disable_call_idle");
        }
        {
            status.push(patches::custom_idle::install(host));
            checkpoint("custom_idle");
        }
        {
            status.push(patches::vc_double_click::install(host));
            checkpoint("vc_double_click");
        }
        {
            status.push(patches::unlimited_accounts::install(host));
            checkpoint("unlimited_accounts");
        }
        {
            status.push(patches::bypass_pin_prompt::install(host));
            checkpoint("bypass_pin_prompt");
        }
        {
            status.push(patches::limitless_screenshare::install(host));
            checkpoint("limitless_screenshare");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::limitless_screenshare::presets::install(host));
            checkpoint("presets");
        }
        {
            status.push(patches::loading_quotes::install(host));
            checkpoint("loading_quotes");
        }
        {
            status.push(patches::media_playback_speed::install(host));
            checkpoint("media_playback_speed");
        }
        {
            status.push(patches::streaming_codec_disabler::install(host));
            checkpoint("streaming_codec_disabler");
        }
        {
            status.push(patches::no_rpc::install(host));
            checkpoint("no_rpc");
        }
        #[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
        {
            status.push(patches::no_system_badge::install(host));
            checkpoint("no_system_badge");
        }
        {
            status.push(patches::volume_booster::install(host));
            checkpoint("volume_booster");
        }
        {
            status.push(patches::block_krisp::install(host));
            checkpoint("block_krisp");
        }
        {
            status.push(patches::unlocked_avatar_zoom::install(host));
            checkpoint("unlocked_avatar_zoom");
        }
        {
            status.push(patches::full_vc_pfp::install(host));
            checkpoint("full_vc_pfp");
        }
        {
            status.push(patches::no_mosaic::install(host));
            checkpoint("no_mosaic");
        }
        {
            status.push(patches::no_onboarding_delay::install(host));
            checkpoint("no_onboarding_delay");
        }
        {
            status.extend(patches::never_pause_previews::install(host));
            checkpoint("never_pause_previews");
        }
        {
            status.push(patches::better_upload_button::install(host));
            checkpoint("better_upload_button");
        }
        {
            status.push(patches::better_youtube_embeds::install(host));
            checkpoint("better_youtube_embeds");
        }
        {
            status.push(patches::no_typing_animation::install(host));
            checkpoint("no_typing_animation");
        }
        {
            status.push(patches::gif_paste::install(host));
            checkpoint("gif_paste");
        }
        {
            status.push(patches::better_folders::install(host));
            checkpoint("better_folders");
        }
        {
            status.push(patches::custom_folder_icons::install(host));
            checkpoint("custom_folder_icons");
        }
        {
            status.push(patches::middle_click_tweaks::install(host));
            checkpoint("middle_click_tweaks");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::instant_screenshare::install(host));
            checkpoint("instant_screenshare");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::quick_switcher::install(host));
            checkpoint("quick_switcher");
            status.push(patches::add_friend::install(host));
            checkpoint("add_friend");
            status.push(patches::super_reactions::install(host));
            checkpoint("super_reactions");
            status.push(patches::role_colors::install(host));
            checkpoint("role_colors");
            status.push(patches::reactors::install(host));
            checkpoint("reactors");
        }
        #[cfg(any(target_os = "macos", target_arch = "aarch64"))]
        {
            status.push(patches::middle_click_tweaks::install_keyboard(host));
            checkpoint("middle_click_tweaks");
        }
        {
            status.push(patches::better_gif_picker::install(host));
            checkpoint("better_gif_picker");
        }
        {
            status.push(patches::better_plus_reacts::install(host));
            checkpoint("better_plus_reacts");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::whitelisted_emojis::install(host));
            checkpoint("whitelisted_emojis");
        }
        {
            status.push(patches::better_poll_details::install(host));
            checkpoint("better_poll_details");
        }
        {
            status.push(patches::better_search::install(host));
            checkpoint("better_search");
        }
        {
            status.push(patches::better_sessions::install(host));
            checkpoint("better_sessions");
        }
        #[cfg(all(any(windows, target_os = "linux"), target_arch = "x86_64"))]
        {
            status.push(components::gif_picker::install(host));
            checkpoint("gif_picker");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::clean_channel_name::install(host));
            checkpoint("clean_channel_name");
        }
        {
            status.push(patches::cleaner_channel_groups::install(host));
            checkpoint("cleaner_channel_groups");
        }
        {
            status.push(patches::client_side_block::install(host));
            checkpoint("client_side_block");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::channel_badges::install(host));
            checkpoint("channel_badges");
        }
        #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_os = "macos")))]
        {
            status.push(patches::channel_tabs::install(host));
            checkpoint("channel_tabs");
        }
        {
            status.push(patches::drag_favorite_emotes::install(host));
            checkpoint("drag_favorite_emotes");
        }
        #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_os = "macos")))]
        {
            status.push(patches::content_warning::install(host));
            checkpoint("content_warning");
        }
        #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_os = "macos")))]
        {
            status.push(patches::copy_file_contents::install(host));
            checkpoint("copy_file_contents");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::crash_handler::install(host));
            checkpoint("crash_handler");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::corrupt_notice::install(host));
            checkpoint("corrupt_notice");
        }
        #[cfg(any(
            all(any(windows, target_os = "linux"), target_arch = "x86_64"),
            all(target_os = "macos", target_arch = "aarch64")
        ))]
        {
            status.push(patches::clips_enhancements::install(host));
            checkpoint("clips_enhancements");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::clip_experiments::install(host));
            checkpoint("clip_experiments");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::declutter::install(host));
            checkpoint("declutter");
        }
        {
            status.push(patches::party_mode::install(host));
            checkpoint("party_mode");
        }
        {
            status.push(patches::picture_in_picture::install(host));
            checkpoint("picture_in_picture");
        }
        {
            status.push(patches::pin_dms::install(host));
            checkpoint("pin_dms");
        }
        {
            status.push(patches::plain_folder_icon::install(host));
            checkpoint("plain_folder_icon");
        }
        {
            status.push(patches::color_sighted::install(host));
            checkpoint("color_sighted");
        }
        {
            status.push(patches::custom_user_colors::install(host));
            checkpoint("custom_user_colors");
        }
        {
            status.push(patches::better_activities::install(host));
            checkpoint("better_activities");
        }
        {
            status.push(patches::banners_everywhere::install(host));
            checkpoint("banners_everywhere");
        }
        {
            status.push(patches::decor::install(host));
            checkpoint("decor");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::no_reply_mention::install(host));
            checkpoint("no_reply_mention");
            status.push(patches::quick_reply::install(host));
            checkpoint("quick_reply");
        }
        {
            status.push(patches::no_role_headers::install(host));
            checkpoint("no_role_headers");
        }
        {
            status.push(patches::force_owner_crown::install(host));
            checkpoint("force_owner_crown");
        }
        {
            status.push(patches::clickable_roles::install(host, &role_click));
            checkpoint("clickable_roles");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::name_changer::install(host));
            checkpoint("name_changer");
        }
        {
            status.push(crate::plugin_api::member_list_decorators::rows::install(host));
            checkpoint("rows");
        }
        {
            status.push(patches::alt_krisp_switch::install(host));
            checkpoint("alt_krisp_switch");
        }
        {
            status.push(patches::advanced_permissions::install(host, &role_click));
            checkpoint("advanced_permissions");
        }
        {
            status.push(patches::always_expand_profiles::install(host));
            checkpoint("always_expand_profiles");
        }
        {
            status.push(patches::always_expand_roles::install(host));
            checkpoint("always_expand_roles");
        }
        {
            status.extend(patches::always_trust::install(host));
            checkpoint("always_trust");
        }
        {
            status.extend(patches::at_someone::install(host));
            checkpoint("at_someone");
        }
        {
            status.push(patches::mic_loopback_tester::install(host));
            checkpoint("mic_loopback_tester");
        }
        {
            status.push(crate::plugin_api::self_voice::install(host));
            checkpoint("self_voice");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::vc_panel_settings::install(host));
            checkpoint("vc_panel_settings");
        }
        {
            status.push(crate::plugin_api::speaking::install(host));
            checkpoint("speaking");
        }
        {
            status.push(crate::plugin_api::messages_loaded::install(host));
            checkpoint("messages_loaded");
        }
        {
            status.push(patches::font_loader::install(host));
            checkpoint("font_loader");
        }
        // Before the two below, which hook the functions that this reads.
        #[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
        {
            status.push(patches::one_ping_per_dm::install(host));
            checkpoint("one_ping_per_dm");
        }
        {
            status.extend(patches::native_audio::install(host));
            checkpoint("native_audio");
        }
        {
            status.push(patches::message_alerts::install(host));
            checkpoint("message_alerts");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::voice_messages_in_background::install(host));
            checkpoint("voice_messages_in_background");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::whos_watching::install(host));
            checkpoint("whos_watching");
        }
        #[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
        {
            status.push(patches::notification_title::install(host));
            checkpoint("notification_title");
        }
        {
            status.push(patches::open_channel::install(host));
            checkpoint("open_channel");
        }
        {
            status.push(patches::authorize_page::install(host));
            checkpoint("authorize_page");
        }
        {
            status.push(patches::account_panel_server_profile::install(host));
            checkpoint("account_panel_server_profile");
        }
        {
            status.push(crate::plugin_api::streamer_mode::install(host));
            checkpoint("streamer_mode");
        }
        {
            status.push(crate::plugin_api::relative_time::install(host));
            checkpoint("relative_time");
        }
        {
            status.push(crate::plugin_api::composer::install(host));
            checkpoint("composer");
        }
        {
            status.push(crate::plugin_api::self_video::install(host));
            checkpoint("self_video");
        }
        {
            status.push(patches::anonymise_file_names::install(host));
            checkpoint("anonymise_file_names");
        }
        {
            status.push(patches::auto_zipper::install(host));
            checkpoint("auto_zipper");
        }
        {
            status.push(patches::edit_attachments::install(host));
            checkpoint("edit_attachments");
        }
        {
            status.push(patches::fix_codeblock_gap::install(host));
            checkpoint("fix_codeblock_gap");
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            status.push(patches::fix_spotify_embeds::install(host));
            checkpoint("fix_spotify_embeds");
        }
        {
            status.push(patches::normalize_message_links::install(host));
            checkpoint("normalize_message_links");
        }
        {
            status.push(patches::no_unblock_to_jump::install(host));
            checkpoint("no_unblock_to_jump");
        }
        {
            status.push(patches::permission_free_will::install(host));
            checkpoint("permission_free_will");
        }
        {
            status.push(patches::always_animate::install(host));
            checkpoint("always_animate");
        }
    } else {
        status.push("native_plugins: host image not found".to_owned());
    }
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    status.push(host.as_ref().map_or_else(
        || "messages: host image not found".to_owned(),
        patches::messages::install,
    ));
    status.push(host.as_ref().map_or_else(
        || "notrack: host image not found".to_owned(),
        plugins::notrack::events::install,
    ));
    if let Some(image) = host.as_ref() {
        status.push(crate::plugin_api::server_list::install_rail_fit(image));
    }
    // Install the sidebar before Phoenix can open settings.
    checkpoint("native plugin hooks");
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    let settings = host.as_ref().map(components::settings::install);
    checkpoint("settings sidebar");
    #[cfg(all(target_arch = "x86_64", any(windows, target_os = "linux")))]
    if let Some(image) = host.as_ref() {
        let gpui = crate::plugin_api::profile_sections::tabs::install(image);
        let leyline = crate::plugin_api::profile_sections::leyline::install(image);
        if (gpui.is_ok() || leyline.is_ok())
            && let Err(err) = crate::plugin_api::profile_sections::tabs::install_open(image)
        {
            status.push(format!("profile_tabs: cannot reset tabs on open, {err}"));
        }
        status.push(match gpui {
            Ok(()) => "profile_tabs: hooked the GPUI tab body".into(),
            Err(err) => format!("profile_tabs: {err}"),
        });
        status.push(match leyline {
            Ok(()) => "profile_tabs: hooked the Leyline tab body".into(),
            Err(err) => format!("profile_tabs: Leyline {err}"),
        });
    }
    #[cfg(all(windows, target_arch = "x86_64"))]
    if let Some(image) = host.as_ref() {
        status.push(components::gpui::surface_hooks::install_draw(image));
        status.push(match components::gpui::surface_hooks::install_surface_styles(image) {
            Ok(()) => "surface classes: native style resolver installed".to_owned(),
            Err(error) => format!("surface classes: unavailable, {error}"),
        });
    }
    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    if let Some(image) = host.as_ref() {
        status.push(match components::gpui::surface_native::install(image) {
            Ok(()) => "surface classes: native inline style resolver installed".to_owned(),
            Err(error) => format!("surface classes: native inline style resolver unavailable, {error}"),
        });
    }
    checkpoint("surface hooks");
    if let Some(image) = &host {
        #[cfg(all(windows, target_arch = "x86_64"))]
        status.push(patches::image_filename::install(image));
        status.push(patches::blur_nsfw::install(image));
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    if let (Some(host), Some(Ok(_))) = (&host, &settings) {
        status.push(components::artwork::install(host));
    }
    #[cfg(target_os = "linux")]
    status.push(plugins::notrack::install());
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    if let Some(host) = &host {
        status.push(patches::title::linux::install(host));
    }
    #[cfg(target_os = "linux")]
    status.push(host.as_ref().map_or_else(
        || "global shortcuts: host image not found".to_owned(),
        patches::global_shortcuts::install,
    ));
    if let (Some(host), true) = (&host, plugins::build_expiry::PLUGIN.enabled()) {
        status.push(plugins::build_expiry::disable(host));
    }
    checkpoint("artwork and final hooks");
    // Discord loads the media library before a thread that starts here gets to run.
    #[cfg(all(windows, target_arch = "x86_64"))]
    patches::block_krisp::preload_media_cache();
    let mut timings = StartupTimings::new(attach_started.elapsed());
    std::thread::spawn(move || {
        if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            log(&format!(
                "loaded into {}",
                std::env::current_exe().map_or_else(|_| "the host".into(), |p| p.display().to_string())
            ));
            log(&format!(
                "Snowcord {} on {} {}",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            ));
            let stages = attach_steps
                .iter()
                .map(|(name, took)| format!("{name} {:.1} ms", took.as_secs_f64() * 1000.0))
                .collect::<Vec<_>>()
                .join(", ");
            log(&format!("attach timings: {stages}"));
            for line in status {
                log(&line);
            }
            timings.run(StartupStep::HookSelfTest, || log(&utils::hook::self_test()));
            timings.run(StartupStep::Repatch, || {
                log(&patches::repatch::start(components::settings::tabs::updater::module()))
            });
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            timings.run(StartupStep::Settings, || match &settings {
                Some(Ok(installed)) => {
                    log(&installed.status);
                    crate::plugin_api::badges::recognition::start();
                    api::styles::sync_online_themes_async();
                    components::settings::tabs::updater::start();
                    components::settings::tabs::cloud::start();
                }
                Some(Err(err)) => log(&format!("settings: {err}")),
                None => {}
            });
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            if host.is_some() {
                api::styles::start_watcher();
            }
            #[cfg(not(target_os = "linux"))]
            timings.run(StartupStep::Notrack, || log(&plugins::notrack::install()));
            #[cfg(target_os = "macos")]
            timings.run(StartupStep::MacosAppkit, || log(&patches::macos_appkit::install()));
            #[cfg(windows)]
            timings.run(StartupStep::WindowsPatches, || {
                log(&patches::krisp::install());
                patches::ctrl_q::install();
                taskbar_icon::title::install();
                taskbar_icon::start();
            });
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            if let Some(host) = &host {
                timings.run(StartupStep::GpuiPrepare, || {
                    if let Err(err) = components::gpui::prepare(host) {
                        log(&format!("GPUI controls unavailable: {err}"));
                    }
                });
            }
            if let Some(host) = &host {
                timings.run(StartupStep::UsersPrepare, || api::users::prepare(host));
            }
            #[cfg(all(any(windows, target_os = "linux"), target_arch = "x86_64"))]
            if let Some(host) = &host {
                components::gif_picker::prepare(host);
            }
            timings.run(StartupStep::BridgeStart, bridge::start);
            if let Some(host) = &host {
                timings.run(StartupStep::ReleaseTables, || {
                    host.release_tables();
                    utils::sys::release_memory_pressure();
                });
            }
            log(&timings.summary());
            if let (Some(host), Some(Ok((path, _)))) = (&host, &answers) {
                #[cfg(windows)]
                let _active = ActiveAnswers::new(path);
                for wait in SAVE_ANSWERS_AFTER {
                    std::thread::sleep(wait);
                    run_startup_step(StartupStep::SaveAnswers, || {
                        #[cfg(all(windows, target_arch = "x86_64"))]
                        patches::block_krisp::save_media_cache();
                        #[cfg(windows)]
                        let saved = save_active_answers(host);
                        #[cfg(not(windows))]
                        let saved = save_answers(host, path);
                        if let Some(saved) = saved {
                            log(&saved);
                        }
                        host.release_tables();
                        utils::sys::release_memory_pressure();
                    });
                }
            }
        })) {
            let why = panic_text(panic.as_ref());
            log(&format!("startup thread stopped by a panic: {why}"));
        }
    });
}

#[derive(Clone, Copy)]
enum StartupStep {
    Attach,
    HookSelfTest,
    Repatch,
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    Settings,
    #[cfg(not(target_os = "linux"))]
    Notrack,
    #[cfg(target_os = "macos")]
    MacosAppkit,
    #[cfg(windows)]
    WindowsPatches,
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    GpuiPrepare,
    UsersPrepare,
    BridgeStart,
    ReleaseTables,
    SaveAnswers,
}

impl StartupStep {
    fn name(self) -> &'static str {
        match self {
            Self::Attach => "attach",
            Self::HookSelfTest => "hook::self_test",
            Self::Repatch => "repatch",
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            Self::Settings => "settings",
            #[cfg(not(target_os = "linux"))]
            Self::Notrack => "notrack",
            #[cfg(target_os = "macos")]
            Self::MacosAppkit => "macos_appkit",
            #[cfg(windows)]
            Self::WindowsPatches => "windows_patches",
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            Self::GpuiPrepare => "gpui::prepare",
            Self::UsersPrepare => "users::prepare",
            Self::BridgeStart => "bridge::start",
            Self::ReleaseTables => "release_tables",
            Self::SaveAnswers => "save_answers",
        }
    }
}

struct StartupTimings {
    steps: Vec<(StartupStep, Duration)>,
}

impl StartupTimings {
    fn new(attach: Duration) -> Self {
        Self {
            steps: vec![(StartupStep::Attach, attach)],
        }
    }

    fn run(&mut self, step: StartupStep, f: impl FnOnce()) {
        let started = Instant::now();
        run_startup_step(step, f);
        self.steps.push((step, started.elapsed()));
    }

    fn summary(&self) -> String {
        let steps: Vec<String> = self
            .steps
            .iter()
            .map(|(step, took)| format!("{} {:.1} ms", step.name(), took.as_secs_f64() * 1000.0))
            .collect();
        format!("startup timings: {}", steps.join(", "))
    }
}

fn run_startup_step(step: StartupStep, f: impl FnOnce()) {
    if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        let why = panic_text(panic.as_ref());
        log(&format!("startup step `{}` panicked: {why}", step.name()));
    }
}

fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".to_owned())
}

fn attach() {
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
        }
        ATTACHED.store(std::process::id(), Ordering::Relaxed);
        // SAFETY: atexit comes from the C runtime every target links, and the callback takes no arguments.
        unsafe { atexit(flush_stores) };
    }
    if let Err(panic) = std::panic::catch_unwind(on_attach) {
        let why = panic_text(panic.as_ref());
        std::thread::spawn(move || {
            log(&format!(
                "attach stopped by a panic, what was hooked before it stays hooked: {why}"
            ));
        });
    }
}

#[cfg(unix)]
static ATTACHED: AtomicU32 = AtomicU32::new(0);

// A forked child keeps the stores but not the threads, only the process that attached writes them.
#[cfg(unix)]
extern "C" fn flush_stores() {
    if ATTACHED.load(Ordering::Relaxed) == std::process::id() {
        api::datastore::flush();
    }
}

// Phoenix quits with _exit, which skips atexit.
#[cfg(all(target_os = "linux", not(test)))]
#[unsafe(no_mangle)]
pub extern "C" fn _exit(status: std::ffi::c_int) -> ! {
    unsafe extern "C" {
        fn syscall(number: std::ffi::c_long, ...) -> std::ffi::c_long;
    }
    const EXIT_GROUP: std::ffi::c_long = if cfg!(target_arch = "aarch64") { 94 } else { 231 };
    flush_stores();
    // SAFETY: exit_group takes only the status.
    unsafe { syscall(EXIT_GROUP, status) };
    std::process::abort()
}

#[cfg(all(target_os = "macos", not(test)))]
#[used]
#[unsafe(link_section = "__DATA,__interpose")]
static EXIT_INTERPOSE: [unsafe extern "C" fn(std::ffi::c_int) -> !; 2] = {
    unsafe extern "C" {
        fn _exit(status: std::ffi::c_int) -> !;
    }
    unsafe extern "C" fn flush_then_exit(status: std::ffi::c_int) -> ! {
        flush_stores();
        // SAFETY: dyld does not interpose the calls of the image that declares the pair.
        unsafe { _exit(status) }
    }
    [flush_then_exit, _exit]
};

const CRASH_REPORTER_IDLE: &str = "this process is Phoenix's crash reporter, the loader stays idle";

fn is_crash_reporter() -> bool {
    std::env::var_os("DISCORD_DESKTOP_CRASH_REPORTER").is_some()
}

/// Phoenix restarts through a short-lived copy of itself, which looks at the closing Phoenix, waits for it to exit and
/// starts the next one. Attaching takes seconds: the closing one is gone by then, and the copy quits without starting any.
#[cfg(any(windows, test))]
fn is_restart_helper(mut args: impl Iterator<Item = std::ffi::OsString>) -> bool {
    args.nth(1).is_some_and(|arg| arg == "--phoenix-relaunch")
}

#[cfg(windows)]
fn is_phoenix_runtime(path: &Path) -> bool {
    let Some(build) = path.parent() else { return false };
    patches::repatch::packaging::runtime_executable(build)
        .is_ok_and(|exe| exe.as_os_str().eq_ignore_ascii_case(path.as_os_str()))
}

#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(_module: *mut std::ffi::c_void, reason: u32, _reserved: *mut std::ffi::c_void) -> i32 {
    const DLL_PROCESS_DETACH: u32 = 0;
    const DLL_PROCESS_ATTACH: u32 = 1;
    if reason == DLL_PROCESS_DETACH {
        api::datastore::flush();
        // The helper exits after the next Phoenix started, and would clear that one's count.
        if !is_restart_helper(std::env::args_os()) {
            crash_guard::closed();
        }
    } else if reason == DLL_PROCESS_ATTACH {
        if !std::env::current_exe().is_ok_and(|path| is_phoenix_runtime(&path)) {
            return 1;
        }
        if is_crash_reporter() {
            std::thread::spawn(|| log(CRASH_REPORTER_IDLE));
        } else if is_restart_helper(std::env::args_os()) {
            std::thread::spawn(|| log("this process is Phoenix's restart helper, the loader stays idle"));
        } else if started_by("sunbird.exe") {
            std::thread::spawn(|| log("Sunbird started Phoenix with its own plugins, Snowcord stays idle"));
        } else if first_loader_in_this_process() {
            components::settings::tabs::startup_timings::enable_capture();
            patches::relaunch::wait_for_previous();
            attach();
        } else {
            std::thread::spawn(|| log("already loaded into this process, the second copy stays idle"));
        }
    }
    1
}

/// Whether the program that started this one has that file name. Two mods in one Phoenix would patch the same code.
#[cfg(windows)]
fn started_by(name: &str) -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct ProcessEntry {
        size: u32,
        usage: u32,
        id: u32,
        heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        priority: i32,
        flags: u32,
        file: [u16; 260],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, id: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry) -> i32;
        fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    const PROCESSES: u32 = 2;
    let own = std::process::id();
    let (mut parent, mut named) = (None, Vec::new());
    // SAFETY: the snapshot is checked and closed, and the entry's size is set before the first call reads it.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(PROCESSES, 0);
        if snapshot as isize == -1 {
            return false;
        }
        let mut entry: ProcessEntry = std::mem::zeroed();
        entry.size = size_of::<ProcessEntry>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            if entry.id == own {
                parent = Some(entry.parent);
            }
            let length = entry.file.iter().position(|&unit| unit == 0).unwrap_or(entry.file.len());
            if String::from_utf16_lossy(&entry.file[..length]).eq_ignore_ascii_case(name) {
                named.push(entry.id);
            }
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    parent.is_some_and(|parent| named.contains(&parent))
}

#[cfg(windows)]
fn first_loader_in_this_process() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(attributes: *const std::ffi::c_void, owned: i32, name: *const u16) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
    }
    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name: Vec<u16> = format!("Local\\Equicord-loader-{}\0", std::process::id())
        .encode_utf16()
        .collect();
    // SAFETY: the name is null-terminated, and the handle is kept open for the life of the process on purpose.
    unsafe {
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_program_that_started_this_one_is_found() {
        assert_eq!(size_of::<usize>(), 8);
        assert!(!super::started_by("sunbird.exe"));
        // A child of this test sees it as the program that started it.
        const CHILD: &str = "EQ_TEST_STARTED_BY";
        if let Ok(name) = std::env::var(CHILD) {
            assert!(super::started_by(&name));
            return;
        }
        let exe = std::env::current_exe().unwrap();
        let name = exe.file_name().unwrap().to_string_lossy().into_owned();
        let child = std::process::Command::new(&exe)
            .args(["--exact", "tests::the_program_that_started_this_one_is_found"])
            .env(CHILD, name)
            .output()
            .unwrap();
        assert!(child.status.success(), "{}", String::from_utf8_lossy(&child.stdout));
    }

    #[test]
    fn only_the_packaged_windows_runtime_attaches() {
        use super::is_phoenix_runtime;
        use crate::patches::repatch::packaging::PACKAGING;

        let build = super::default_home().join("phoenix-runtime");
        std::fs::create_dir_all(&build).unwrap();
        let manifest = build.join(PACKAGING);
        assert!(!is_phoenix_runtime(&build.join("Discord.exe")));
        std::fs::write(&manifest, "invalid").unwrap();
        assert!(!is_phoenix_runtime(&build.join("Discord.exe")));
        for runtime in [
            "Discord.exe",
            "DiscordPTB.exe",
            "DiscordCanary.exe",
            "DiscordDevelopment.exe",
        ] {
            std::fs::write(
                &manifest,
                serde_json::json!({ "runtime_executable": runtime }).to_string(),
            )
            .unwrap();
            assert!(is_phoenix_runtime(&build.join(runtime.to_ascii_lowercase())));
            for helper in [
                "discord_media.exe",
                "DiscordSystemHelper.exe",
                "DiscordHookHelper.exe",
                "DiscordHookHelper64.exe",
                "video-codec-probe.exe",
                "Discord Helper (Crash Handler).exe",
            ] {
                assert!(!is_phoenix_runtime(&build.join(helper)), "{helper}");
            }
        }
    }

    #[test]
    fn only_the_first_loader_in_a_process_attaches() {
        assert!(super::first_loader_in_this_process());
        assert!(!super::first_loader_in_this_process());
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
#[used]
#[unsafe(link_section = ".init_array")]
static CTOR: extern "C" fn() = {
    extern "C" fn ctor() {
        #[cfg(target_os = "linux")]
        if !std::env::current_exe().is_ok_and(|path| {
            path.file_name().is_some_and(|name| {
                name == "discord-phoenix"
                    || name == "DiscordDevelopment"
                    || path.parent().is_some_and(|build| {
                        patches::repatch::packaging::runtime_executable(build).is_ok_and(|exe| exe == path)
                    })
            })
        }) {
            return;
        }
        if is_crash_reporter() {
            log(CRASH_REPORTER_IDLE);
            return;
        }
        attach();
    }
    ctor
};

#[cfg(target_os = "macos")]
#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static CTOR: extern "C" fn() = {
    extern "C" fn ctor() {
        if !std::env::current_exe().is_ok_and(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("Discord") && !name.contains("Helper"))
                && path.parent().is_some_and(|dir| dir.ends_with("Contents/MacOS"))
        }) {
            return;
        }
        if is_crash_reporter() {
            log(CRASH_REPORTER_IDLE);
            return;
        }
        // Phoenix re-execs itself with its malloc settings unless this is set.
        if std::env::var_os("DISCORD_DESKTOP_MALLOC_REEXEC").is_none() {
            log("macOS: skipping the image before Phoenix's malloc re-exec");
            return;
        }
        patches::relaunch::remember_preload();
        // SAFETY: this constructor runs before Phoenix's main, so no other thread reads the environment.
        unsafe { std::env::remove_var("DYLD_INSERT_LIBRARIES") };
        log("macOS: attaching to the re-exec'd Phoenix image");
        attach();
    }
    ctor
};

pub(crate) fn home() -> PathBuf {
    if let Some(dir) = std::env::var_os("EQUICORD_HOME") {
        return PathBuf::from(dir);
    }
    default_home()
}

#[cfg(test)]
static TEST_HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(test)]
fn default_home() -> PathBuf {
    unsafe extern "C" {
        fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
    }
    extern "C" fn remove_test_home() {
        if let Some(home) = TEST_HOME.get() {
            let _ = std::fs::remove_dir_all(home);
        }
    }
    TEST_HOME
        .get_or_init(|| {
            let started = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            // SAFETY: atexit comes from the C runtime every target links, and the callback takes no arguments.
            unsafe { atexit(remove_test_home) };
            std::env::temp_dir().join(format!("eq-test-home-{}-{started}", std::process::id()))
        })
        .clone()
}

#[cfg(not(test))]
fn default_home() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
        base.join("Snowcord")
    }
    #[cfg(unix)]
    {
        if let Some(data) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(data).join("equicord");
        }
        let home = std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from);
        home.join(".local/share/equicord")
    }
}

pub(crate) fn phoenix_install() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .ancestors()
        .find(|dir| {
            dir.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("phoenix-"))
        })
        .map(Path::to_owned)
}

pub(crate) fn phoenix_home() -> Option<PathBuf> {
    if let Some(installed) = phoenix_install() {
        return Some(installed.with_file_name("phoenix"));
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA").map(|root| PathBuf::from(root).join("DiscordPhoenix"))
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|config| config.join("discord-phoenix"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/libdiscord"))
    }
}

struct OpenLog {
    home: PathBuf,
    file: std::sync::Arc<std::fs::File>,
    opened: std::time::Instant,
}

// How long a log file somebody deleted or moved away may keep taking lines.
const LOG_REOPEN: std::time::Duration = std::time::Duration::from_secs(1);

// The log file of this home. It stays open for a while, so a line costs one write and not an
// open. The file is opened outside the lock.
fn log_file(home: &Path) -> Option<std::sync::Arc<std::fs::File>> {
    static OPEN: std::sync::Mutex<Option<OpenLog>> = std::sync::Mutex::new(None);
    let open = || OPEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let last = {
        let mut open = open();
        let log = open.as_mut().filter(|log| log.home == home);
        match log {
            Some(log) if log.opened.elapsed() < LOG_REOPEN => return Some(log.file.clone()),
            Some(log) => {
                log.opened = std::time::Instant::now();
                Some(log.file.clone())
            }
            None => None,
        }
    };
    let _ = std::fs::create_dir_all(home);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("equicord.log"));
    let Ok(file) = file else {
        return last;
    };
    let file = std::sync::Arc::new(file);
    *open() = Some(OpenLog {
        home: home.to_owned(),
        file: file.clone(),
        opened: std::time::Instant::now(),
    });
    Some(file)
}

pub(crate) fn log(message: &str) {
    let Some(file) = log_file(&home()) else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let line = format!(
        "[loader] {message} (pid {}, unix_ms {timestamp})
",
        std::process::id()
    );
    let _ = (&*file).write_all(line.as_bytes());
}

#[cfg(test)]
mod startup_timing_tests {
    use super::{Duration, StartupStep, StartupTimings};
    use crate::api::settings_model::tests::Home;

    #[test]
    fn the_summary_names_each_step_with_its_duration_in_milliseconds() {
        let mut timings = StartupTimings::new(Duration::from_micros(812_449));
        timings.steps.push((StartupStep::Repatch, Duration::from_micros(1_240)));
        timings.steps.push((StartupStep::BridgeStart, Duration::ZERO));
        timings.steps.push((StartupStep::ReleaseTables, Duration::from_secs(2)));
        assert_eq!(
            timings.summary(),
            "startup timings: attach 812.4 ms, repatch 1.2 ms, bridge::start 0.0 ms, release_tables 2000.0 ms"
        );
    }

    #[test]
    fn a_step_that_panics_is_still_timed() {
        let home = Home::new("startup-timings");
        let mut timings = StartupTimings::new(Duration::ZERO);
        timings.run(StartupStep::HookSelfTest, || panic!("self test failed"));
        assert!(matches!(timings.steps.as_slice(), [_, (StartupStep::HookSelfTest, _)]));
        let log = std::fs::read_to_string(home.join("equicord.log")).unwrap_or_default();
        assert!(log.contains("[loader] startup step `hook::self_test` panicked: self test failed (pid "));
    }
}

#[cfg(test)]
mod restart_helper_tests {
    fn helper(args: &[&str]) -> bool {
        super::is_restart_helper(args.iter().map(|&arg| arg.into()))
    }

    #[test]
    fn only_the_copy_that_restarts_phoenix_is_the_helper() {
        assert!(helper(&["Discord.exe", "--phoenix-relaunch", "372", "1234"]));
        assert!(!helper(&["Discord.exe"]));
        assert!(!helper(&["Discord.exe", "--start-minimized"]));
        assert!(!helper(&["Discord.exe", "--url", "--phoenix-relaunch"]));
    }
}

#[cfg(test)]
mod panic_tests {
    #[test]
    fn a_panic_is_named_by_its_message() {
        let literal = std::panic::catch_unwind(|| panic!("no code section")).unwrap_err();
        assert_eq!(super::panic_text(literal.as_ref()), "no code section");
        let formatted = std::panic::catch_unwind(|| panic!("index {} of {}", 7, 3)).unwrap_err();
        assert_eq!(super::panic_text(formatted.as_ref()), "index 7 of 3");
        let other = std::panic::catch_unwind(|| std::panic::panic_any(5u8)).unwrap_err();
        assert_eq!(super::panic_text(other.as_ref()), "no message");
    }
}

#[cfg(test)]
mod home_tests {
    use std::path::PathBuf;

    fn home_without_the_variable() -> PathBuf {
        let _lock = crate::api::settings_model::tests::LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let set = std::env::var_os("EQUICORD_HOME");
        // SAFETY: the test holds LOCK, so no other test uses the variable.
        unsafe { std::env::remove_var("EQUICORD_HOME") };
        let home = super::home();
        if let Some(dir) = set {
            // SAFETY: the test holds LOCK, so no other test uses the variable.
            unsafe { std::env::set_var("EQUICORD_HOME", dir) };
        }
        home
    }

    #[test]
    fn a_test_without_a_home_set_stays_in_its_own_temp_folder() {
        let home = home_without_the_variable();
        assert_eq!(home.parent(), Some(std::env::temp_dir().as_path()));
        assert!(
            home.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&format!("eq-test-home-{}-", std::process::id())))
        );
    }

    #[test]
    fn a_settings_file_left_by_an_earlier_process_with_the_same_pid_is_not_read() {
        let earlier = std::env::temp_dir().join(format!("eq-test-home-{}", std::process::id()));
        std::fs::create_dir_all(earlier.join("settings")).unwrap();
        std::fs::write(earlier.join("settings").join("settings.json"), r#"{ "stale": true }"#).unwrap();
        let home = home_without_the_variable();
        std::fs::remove_dir_all(&earlier).unwrap();
        assert!(
            !home.starts_with(&earlier),
            "{} is the folder an earlier process left",
            home.display()
        );
    }
}

#[cfg(test)]
mod log_tests {
    use crate::api::settings_model::tests::Home;

    // Other tests may log into the same home meanwhile, so only these lines are compared.
    fn lines(home: &std::path::Path) -> Vec<String> {
        let text = std::fs::read_to_string(home.join("equicord.log")).unwrap_or_default();
        text.lines()
            .filter_map(|line| line.strip_prefix("[loader] log test ")?.split(" (pid ").next())
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn lines_go_to_the_log_of_the_home_set_when_they_are_written() {
        let first = Home::new("log");
        super::log("log test one");
        super::log("log test two");
        let second = first.join("second");
        // SAFETY: the test holds LOCK, so no other test uses the variable.
        unsafe { std::env::set_var("EQUICORD_HOME", &second) };
        super::log("log test three");
        // SAFETY: the test holds LOCK, so no other test uses the variable.
        unsafe { std::env::set_var("EQUICORD_HOME", &*first) };
        super::log("log test four");
        assert_eq!(lines(&first), ["one", "two", "four"]);
        assert_eq!(lines(&second), ["three"]);
    }

    #[test]
    fn a_log_file_deleted_or_moved_away_is_made_again_after_the_reopen_time() {
        let home = Home::new("log-deleted");
        let wait = super::LOG_REOPEN + std::time::Duration::from_millis(200);
        super::log("log test one");
        std::fs::remove_file(home.join("equicord.log")).unwrap();
        std::thread::sleep(wait);
        super::log("log test two");
        assert_eq!(lines(&home), ["two"]);
        std::fs::rename(home.join("equicord.log"), home.join("moved.log")).unwrap();
        std::fs::write(home.join("equicord.log"), "").unwrap();
        std::thread::sleep(wait);
        super::log("log test three");
        assert_eq!(lines(&home), ["three"]);
    }

    #[test]
    fn lines_written_by_several_threads_at_once_stay_whole() {
        let home = Home::new("log-threads");
        std::thread::scope(|scope| {
            for thread in 0..4 {
                scope.spawn(move || {
                    for line in 0..50 {
                        super::log(&format!("log test {thread}-{line}"));
                    }
                });
            }
        });
        let mut written = lines(&home);
        written.sort();
        let mut expected: Vec<String> = (0..4)
            .flat_map(|thread| (0..50).map(move |line| format!("{thread}-{line}")))
            .collect();
        expected.sort();
        assert_eq!(written, expected);
    }
}
