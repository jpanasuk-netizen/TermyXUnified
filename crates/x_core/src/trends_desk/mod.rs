//! Trends Desk domain for Termy X.
//!
//! Live posts come from OpenCLI only. The desktop window renders them.
//! A failed fetch keeps the last saved report labeled cached and does not
//! write a fixture success. Publishing stays on the existing confirm path.

mod agents;
mod autoscroll;
mod brand_playbook;
mod cards;
mod carousel;
mod dankoe;
pub mod db;
mod desk_cmd;
mod domain;
mod fetch;
mod formats;
mod grok_take;
mod growth;
mod hermes_draft;
mod lifecycle;
mod linked;
mod log;
mod media;
mod pack;
mod parse;
pub mod post_studio;
mod repost;
mod retry;
mod sent;
mod snap;
mod store;
mod take_hist;
mod take_steer;
mod takes;
mod viral_hooks;

pub use agents::{
    AgentPane, DraftRoute, HERMES_BASE, HERMES_HEALTH_PATH, HERMES_MODEL, HERMES_VYCE_LABEL,
    HermesAuth, Launch, PromptCli, VYCE_DIRECT_BASE, VYCE_LABEL, VYCE_MODEL,
    api_server_key_from_env_file, api_server_key_from_yaml, choose_hermes_key, default_command,
    draft_hermes_variants, execute_draft, hermes_auth, hermes_body, hermes_health_request,
    hermes_health_url, hermes_key_resolved, hermes_models_line, hermes_models_request, hermes_pill,
    known_hermes_exe, missing_line, plan_agent_draft, plan_hermes_draft, redact_secret,
    reply_prompt, resolve_hermes_key, resolve_launch, seed_agent_block, take_log_line,
    variants_from_draft, vyce_auth, vyce_complete, vyce_direct_auth, vyce_request,
    write_hermes_settings,
};
pub use autoscroll::{
    AutoScroll, DEAD_ZONE, HOLD_MOVE, MARKER_SIZE, PANE_AGENT, PANE_BOARD, PANE_BODY, PANE_FEED,
    PANE_LINK, PANE_ROOT, SPEED_PER_PX, TICK_MS, WHEEL_LINE_PX, clamp_offset, pane_ids,
    wheel_delta,
};
pub use cards::{
    COMPANION_HEIGHT, COMPANION_WIDTH, DOCK_WIDTH, DRAFTING_PLACEHOLDER, DeskFrame, EditPopout,
    LOCKED_OPEN_WIDTH, PinkPost, ReplyPhase, SELECT_CYAN, SELECT_PINK, SubjectPage,
    TAKE_CARD_WIDTH, TakeDraft, TakeFrame, TakeProvider, TweetCard, WINDOW_PAD, apply_send_result,
    apply_variant, card_columns, card_from_post, char_count, close_editor, collapse_dock,
    commit_send, draft_click_queues_a_file, draft_take, edit_reply, editor_on_draft_click,
    editor_send, expand_locked, expand_right, expand_to_full, fill_reply_if_waiting,
    frame_from_parts, layout_takes, move_selection, offline_take, open_editor, open_width,
    page_index, page_label, pink_box_controls, pink_post_button, remember_width,
    reply_needs_a_take, request_send, scroll_by, scroll_of, select_take, selection_after_card,
    selection_after_empty, selection_colors, send_is_busy, short_take_note, subject_pages,
    take_column_count, takes_for_posts, text_after_take, text_to_post, toggle_dock, tone_variants,
    turn_page, wrap_token,
};
pub use carousel::{
    Slide, cli_take_prompt, draft_post_label, draft_reply_label, failure_banner,
    handle_from_status, indicator, next_providers, run_take_fallback, slide,
};
pub use dankoe::*;
pub use desk_cmd::{
    find_cached_post, list_drafts, queue_reply, save_draft, search_subject, takes_for_tweet,
    topic_by_subject,
};
pub use domain::{
    ChangeTag, ColumnView, DeskSettings, GPU_NOTE, IMAGE_QUOTE_NOTE, Nav, OutcomeKind, Phase,
    RunOutcome, SourcePost, StoredReport, Surface, Topic, VISIBLE_NAME, chicago_stamp,
    column_count_for_width, column_from_cache, column_from_outcome, column_loading,
    column_loading_keep, daily_due, default_search_source, default_sort, default_topics, diff_urls,
    draft_text_from_title, filter_posts, fixture_column, idea_from, outcome_error,
    reply_dry_run_args, search_query, shift_index, slug_id, surface_after_nav, topic_id_ok,
};
pub use fetch::{
    DESK_PROFILE, DraftPrep, InspectedPost, InspectedReply, OpenCliDesk, SEARCH_TIMEOUT,
    SessionState, SessionStatus, desk_profile, desk_profile_missing, detect_opencli_handle,
    engage_opencli, handoff_draft_to_termy_x, post_reply_opencli, post_tweet_opencli,
    prepare_draft, prepare_draft_file, refuse_unsafe_cli_name, run_topics, search_args,
};
pub use grok_take::{
    GrokModel, bind_grok_model, bind_grok_stream, parse_grok_models, refresh_grok_models,
    run_grok_prompt, take_cleared_grok_model,
};
pub use growth::{
    DEFAULT_REPLY_GOAL, GOLDEN_REPLY_RULES, QUESTION_TONE, REPLY_GOAL_CHOICES, SHORT_POST_WORDS,
    invites_an_answer, next_reply_goal, opener_report, reply_goal_line, reply_goal_or_default,
    word_count,
};
pub use hermes_draft::{hermes_plain_prompt, hermes_take, hermes_take_toned};
pub use lifecycle::{
    DeskSession, EscapeEffect, OffUiRequest, PruneLog, RefreshPress, child_is_gone,
    click_after_scroll, escape_effect, escape_requests_quit, focus_loss_closes_the_window,
    press_refresh, prune_backups, quit_dialog_for_agents, reap_child, start_off_ui,
};
pub use linked::{LinkedRead, StatusRef, linked_from_stdout, parse_status_ref, status_args};
pub use log::{
    append_desk_log, exit_log_line, exit_reason, install_panic_log, note_exit_reason,
    panic_log_line, redact_log, remember_exit, should_log_model_failure,
};
pub use media::{
    CLOSE_HIT, CLOSE_ICON, MediaClick, QuotedTweet, TileBox, cache_name, cached_file,
    card_click_drafts, click_drafts_a_card, close_hit_box, grid_inside, items_from_post,
    media_cache_dir, media_click, play_badge, player_origin, preview_url, quoted_from_post,
    read_cached, tile_grid, write_cached,
};
pub use pack::{
    CardFilter, ComposerRead, DeskKey, HitItem, PAGE_BAR_H, PAGE_BAR_HIT, POSTED_BORDER_PX,
    PackFile, PostFace, ReplyMark, SavedTake, SearchEdit, TakeTone, append_take_draft,
    apply_filters, card_is_posted, copied_mark, copy_all, copy_entry, delete_draft, desk_key,
    distinct_variants, flip_variant, format_clock, format_post_time, heat_badge, heat_line,
    heat_score, hud_line, load_pack, local_offset_secs, new_ids, next_click_reaches,
    next_refresh_text, next_tone, page_after_key, panel_tone_name, panel_tones, post_button_text,
    post_log_line, post_reply_label, posts_on_ctrl_enter, provider_drafts, quote_seed,
    read_composer, refresh_due, refresh_is_search_only, remember_saved_take, remember_take,
    replied_badge, reply_link, reply_receipt, rewrite_draft, save_pack, saved_drafts_label,
    search_edit, search_label, search_page_name, sends_on_key, should_auto_refresh, sort_by_heat,
    status_id,
};
pub use parse::{
    ParseError, as_post_list, parse_json_blob, posts_from_stdout, unwrap_opencli_data,
};
pub use retry::{
    RETRY_BACKOFF, VYCE_RETRYING, bind_retry_notice, flatten_error, is_retryable, retry_result,
    vyce_busy_line,
};
pub use sent::{chicago_offset_secs, chicago_ymd, sent_today_and_total};
pub use snap::{
    SeenWindow, Snap, SnapSource, WindowRect, WriteGate, XlArea, area_gate, attach_plan,
    clamp_outer, is_termy_x_title, pick_termy_host, snap_beside, snap_tracked, termy_areas,
};
pub use store::{
    DATA_DIR_ENV, DATA_FOLDER, DIR_NAME, DeskStore, drafts_file, termy_xl_data_root,
    within_termy_x_config,
};
pub use take_hist::{
    TAKE_HISTORY_MAX, TREG_DESK_LIMIT, apply_viral_sort, begin_tone_replace, engagement_score,
    rank_fetched_posts, restore_saved_take, take_should_be_archived, takes_for_card,
    text_after_tone_take, treg_missing_key_message,
};
pub use take_steer::{
    AnalysisGuard, PostAnalysis, active_analysis_block, analysis_prompt, bind_take_analysis,
    cached_analysis, cached_why_popping, flatten_one_line, parse_analysis, steer_post,
    unique_takes_by_text, why_popping_line,
};
pub use takes::{
    CLICK_TO_DRAFT, DeskEvent, GROK_TAKE_TIMEOUT, HERMES_TAKE_TIMEOUT, HONEST_PREFIX, PROBE_PROMPT,
    PROBE_TIMEOUT, TAKE_CHAIN, TAKE_TIMEOUT, TakeSources, accept_lines, admit_grok, agent_work_dir,
    agy_credit_error, agy_print_args, agy_print_text, apply_hidden_command, background_grok_spawn,
    base_provider_menu, canonical_provider, chain_order, choose_chain, halt_takes,
    hidden_agent_draft, honest_failure, interactive_command, is_provider_failure,
    is_template_angle, is_termy_x_image, menu_with_models, merge_attempts, migrate_saved_provider,
    models_from_openai, muse_needs_trust, muse_trust_line, probe_cli_args, probe_openai,
    provider_kind, provider_label, provider_model, resume_takes, retain_grok_jobs, run_take_chain,
    run_take_chain_with, settle_variants, specific_transport_error, take_chain_order, take_spawns,
    takes_halted, verify_status, with_grok_stub,
};
pub use brand_playbook::{
    BRAND_PLAYBOOK, PLAYBOOK_FILE, PlaybookProgress, PlaybookStep, load_playbook, playbook_file,
    playbook_status_line, save_playbook,
};
pub use formats::{
    CONTENT_FORMATS, ContentFormat, FormatGuard, active_take_format, bind_take_format,
    bind_take_format_for_post, format_by_id, format_catalog_brief, format_picks_msg,
    format_prompt_line, next_format_id, parse_format_ids, parse_format_picks_msg,
    recommend_formats, reply_format_hint,
};
pub use post_studio::*;
pub use viral_hooks::{
    HookGuard, VIRAL_HOOKS, ViralHook, active_take_hook, bind_take_hook, bind_take_hook_for_post,
    hook_by_id, hook_catalog_brief, hook_pattern_report, hook_picks_msg, hook_prompt_line,
    match_opening_hook, next_hook_id, opens_with_hook, parse_hook_ids, parse_hook_picks_msg,
    recommend_hooks, reply_hook_hint, resolve_hook, send_bound_hook,
};

const SYNTHETIC_OPENCLI: &str = include_str!("synthetic_opencli.json");

/// Clearly labeled sample rows for the `--fixture` window. Not a live fetch.
pub fn synthetic_fixture_posts() -> Vec<SourcePost> {
    posts_from_stdout(SYNTHETIC_OPENCLI).unwrap_or_default()
}

#[cfg(test)]
mod fixture_tests {
    use super::*;

    #[test]
    fn synthetic_fixture_is_labeled_and_not_a_live_phase() {
        let posts = synthetic_fixture_posts();
        assert!(posts.len() >= 2);
        assert!(
            posts
                .iter()
                .all(|post| post.text.contains("SYNTHETIC FIXTURE"))
        );
        let view = fixture_column(&Topic::law(), posts);
        assert_eq!(view.phase, Phase::Fixture);
        assert_ne!(view.phase, Phase::Fresh);
        assert!(view.banner.contains("not a live fetch"));
    }

    #[test]
    fn xl_reads_termy_x_ai_settings_without_taking_its_directory() {
        let mut xl = XConfig::default();
        xl.config_dir = std::path::PathBuf::from("/xl");
        let mut termy = XConfig::default();
        termy.config_dir = std::path::PathBuf::from("/termy");
        termy.ai_base_url = "https://vyce.example/v1".into();
        termy.ai_model = "glm-5.3-flash".into();
        termy.ai_api_key = "secret-key".into();
        termy.ai_explicit = true;
        copy_ai_if_unset(&mut xl, &termy);
        assert_eq!(xl.ai_endpoint().0, "https://vyce.example/v1");
        assert_eq!(xl.ai_endpoint().1, "glm-5.3-flash");
        assert_eq!(xl.ai_api_key, "secret-key");
        assert_eq!(xl.config_dir, std::path::PathBuf::from("/xl"));
        xl.ai_explicit = true;
        xl.ai_base_url = "http://xl-local/v1".into();
        copy_ai_if_unset(&mut xl, &termy);
        assert_eq!(xl.ai_endpoint().0, "http://xl-local/v1");
    }
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::config::XConfig;
use crate::io::CommandRunner;

pub fn isolated_opencli_config(data_root: &std::path::Path) -> XConfig {
    let mut config = XConfig::load(data_root);
    config.official_enabled = false;
    if !config.ai_explicit {
        let shared = XConfig::load(&crate::config::default_config_dir());
        copy_ai_if_unset(&mut config, &shared);
    }
    config.config_dir = data_root.to_path_buf();
    config
}

/// Read Termy X's draft endpoint into XL when XL has none of its own.
/// Does not change `config_dir` and does not write the Termy X file.
pub fn copy_ai_if_unset(into: &mut XConfig, from: &XConfig) {
    if into.ai_explicit || !from.ai_explicit {
        return;
    }
    into.ai_base_url = from.ai_base_url.clone();
    into.ai_model = from.ai_model.clone();
    into.ai_key_env = from.ai_key_env.clone();
    if into.ai_api_key.trim().is_empty() {
        into.ai_api_key = from.ai_api_key.clone();
    }
    into.ai_explicit = true;
}

pub fn run_saved_topic(
    runner: Arc<dyn CommandRunner>,
    topic_id: &str,
    focus: Option<&str>,
    data_root: &std::path::Path,
) -> Result<Vec<RunOutcome>, String> {
    let store = DeskStore::open_isolated(data_root)?;
    let config = isolated_opencli_config(data_root);
    let mut settings = store.load_settings();
    if let Some(focus) = focus.map(str::trim).filter(|value| !value.is_empty()) {
        settings.focus = focus.to_string();
        store.save_settings(&settings)?;
    }
    let topics = store.load_topics();
    let selected: Vec<Topic> = if topic_id == "all" {
        topics
    } else {
        topics
            .into_iter()
            .filter(|topic| topic.id == topic_id)
            .collect()
    };
    if selected.is_empty() {
        return Err(format!("unknown column `{topic_id}`"));
    }
    let desk = OpenCliDesk::new(&config, runner);
    let cancel = AtomicBool::new(false);
    let outcomes = run_topics(&desk, &selected, &settings, &cancel);
    let now = crate::time::unix_now();
    for outcome in &outcomes {
        if outcome.kind.writes_report() {
            store.write_fresh(outcome, now)?;
        }
    }
    Ok(outcomes)
}

pub fn format_outcomes(outcomes: &[RunOutcome]) -> String {
    let mut text = String::new();
    for outcome in outcomes {
        text.push_str(&format!(
            "{}  {}  wrote={}\n",
            outcome.topic_id,
            outcome.kind.as_str(),
            outcome.kind.writes_report()
        ));
        if outcome.kind == OutcomeKind::Fresh {
            text.push_str(&outcome.markdown);
        } else {
            text.push_str(&outcome.message);
            text.push('\n');
        }
        text.push('\n');
    }
    text
}
