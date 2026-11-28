//! Guided Create Post / Post Studio in Termy XL powered by Dan Koe's
//! Content Map & 6-Part Hook Check, Ben Chan's 44 Viral Hooks, Wiz's 15
//! Content Formats, and Smidstrup's crisp conversation opener rules.

use std::path::PathBuf;

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, SharedString, Styled, div, px,
    rgb,
};
use termy_x::draft_edit::{Motion, ReplyEditor, ReplyLayout};
use termy_x::trends_desk::{
    PostMethod, SourcePost, StudioQuality, StudioRequest, Surface, TakeProvider, VaultEntry,
    analyze_post_quality, cycle_format_id, cycle_hook_id, detect_opencli_handle, format_by_id,
    format_row_label, hook_by_id, hook_row_label, parse_studio_variants, post_tweet_opencli,
    run_plain_prompt_with_provider, split_thread_parts, studio_hooks_pack_prompt,
    studio_post_prompt, studio_sharpen_prompt, studio_summary_format_tip, within_termy_x_config,
};

use super::design::*;
use super::{Field, TrendsDesk, button};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StudioGenMode {
    Angles,
    Hooks,
    Sharpen,
}

#[derive(Clone)]
pub(crate) struct StudioUi {
    pub(crate) topic: String,
    pub(crate) subtopic: String,
    pub(crate) idea: String,
    pub(crate) notes: String,
    pub(crate) quote_url: String,
    pub(crate) method: PostMethod,
    pub(crate) tone: String,
    pub(crate) hook_id: Option<u8>,
    pub(crate) format_id: Option<u8>,
    pub(crate) editor: ReplyEditor,
    pub(crate) layout: ReplyLayout,
    pub(crate) dragging: bool,
    pub(crate) variants: Vec<String>,
    pub(crate) active_variant: usize,
    pub(crate) media: Vec<PathBuf>,
    pub(crate) generating: bool,
    pub(crate) publishing: bool,
    pub(crate) picking_media: bool,
    pub(crate) confirm_publish: bool,
    pub(crate) status: String,
    pub(crate) published_url: Option<String>,
    pub(crate) generation: u64,
}

impl Default for StudioUi {
    fn default() -> Self {
        Self {
            topic: String::new(),
            subtopic: String::new(),
            idea: String::new(),
            notes: String::new(),
            quote_url: String::new(),
            method: PostMethod::Auto,
            tone: "Smart".into(),
            hook_id: None,
            format_id: None,
            editor: ReplyEditor::new(""),
            layout: ReplyLayout::default(),
            dragging: false,
            variants: Vec::new(),
            active_variant: 0,
            media: Vec::new(),
            generating: false,
            publishing: false,
            picking_media: false,
            confirm_publish: false,
            status: String::new(),
            published_url: None,
            generation: 0,
        }
    }
}

fn studio_clip(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        format!("{}…", flat.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}

fn section_box() -> gpui_kit::Div {
    div()
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BD_FOCUS))
        .flex()
        .flex_col()
        .gap(px(8.0))
}

fn studio_motion(key: &str, command: bool) -> Option<Motion> {
    Some(match (key, command) {
        ("left", false) => Motion::Left,
        ("right", false) => Motion::Right,
        ("left", true) => Motion::WordLeft,
        ("right", true) => Motion::WordRight,
        ("up", _) => Motion::Up,
        ("down", _) => Motion::Down,
        ("home", false) => Motion::Home,
        ("end", false) => Motion::End,
        ("home", true) => Motion::DocStart,
        ("end", true) => Motion::DocEnd,
        _ => return None,
    })
}

impl TrendsDesk {
    /// Active provider and isolated config without falling back silently.
    pub(crate) fn apply_provider_config(
        &self,
    ) -> (termy_x::trends_desk::TakeProvider, termy_x::XConfig) {
        let saved = &self.settings.take_provider;
        let provider = termy_x::trends_desk::provider_kind(saved);
        let mut config = self.config.clone();
        if provider == TakeProvider::Hermes {
            config.hermes_model = termy_x::trends_desk::HERMES_MODEL.to_string();
            config.hermes_api_key =
                termy_x::trends_desk::hermes_key_resolved(&config.hermes_api_key);
        }
        if provider == TakeProvider::Vyce
            && let Some(model) = termy_x::trends_desk::provider_model(saved)
        {
            config.ai_model = model;
            config.ai_explicit = true;
        }
        if provider == TakeProvider::Custom {
            config.ai_base_url = self.settings.custom_base.clone();
            config.ai_model = self.settings.custom_model.clone();
            config.ai_key_env = self.settings.custom_key_env.clone();
            config.ai_api_key.clear();
        }
        (provider, config)
    }

    pub(crate) fn studio_request(&self) -> StudioRequest {
        StudioRequest {
            topic: self.studio.topic.clone(),
            subtopic: self.studio.subtopic.clone(),
            idea: self.studio.idea.clone(),
            point_a: self.dk.map.point_a.clone(),
            point_b: self.dk.map.point_b.clone(),
            notes: self.studio.notes.clone(),
            method: Some(self.studio.method),
            tone: self.studio.tone.clone(),
            hook_id: self.studio.hook_id,
            format_id: self.studio.format_id,
            focus: self.settings.focus.clone(),
            reply_as: self.settings.reply_as.clone(),
            quote_url: self.studio.quote_url.clone(),
        }
    }

    pub(crate) fn open_studio_from_idea(&mut self, t: usize, s: usize, i: usize, cx: &mut Context<Self>) {
        if let Some(topic) = self.dk.map.topics.get(t)
            && let Some(sub) = topic.subtopics.get(s)
            && let Some(idea) = sub.ideas.get(i)
        {
            self.studio.topic = topic.name.clone();
            self.studio.subtopic = sub.name.clone();
            self.studio.idea = idea.text.clone();
            self.studio.quote_url.clear();
            self.studio.confirm_publish = false;
            self.studio.published_url = None;
            self.studio.status = format!("Loaded Content Map idea into Studio ({} › {}).", topic.name, sub.name);
            self.surface = Surface::PostStudio;
            cx.notify();
        }
    }

    pub(crate) fn open_studio_remix_vault(&mut self, entry: &VaultEntry, cx: &mut Context<Self>) {
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        let reasons = entry.reasons.join("; ");
        self.studio.idea = format!(
            "Write a fresh post using this winner's angle about {}",
            if self.studio.topic.trim().is_empty() {
                "my niche"
            } else {
                self.studio.topic.trim()
            }
        );
        self.studio.notes = format!(
            "Winning reference (@{}, {} likes):\n{}\nWhy it worked: {reasons}",
            entry.author.trim_start_matches('@'),
            entry.likes,
            entry.text.trim()
        );
        self.studio.method = PostMethod::WinnerRemix;
        self.studio.quote_url.clear();
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = format!("Loaded @{} winner to remix cleanly into your own words.", entry.author.trim_start_matches('@'));
        self.surface = Surface::PostStudio;
        cx.notify();
    }

    pub(crate) fn open_studio_from_post(
        &mut self,
        post: &SourcePost,
        as_quote: bool,
        seed_draft: &str,
        cx: &mut Context<Self>,
    ) {
        self.close_popout();
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        let author = post.author.trim().trim_start_matches('@');
        if as_quote {
            self.studio.method = PostMethod::QuoteTake;
            self.studio.quote_url = post.url.clone();
            self.studio.idea = format!("Sharp angle on @{author}'s post");
        } else {
            self.studio.method = PostMethod::Auto;
            self.studio.quote_url.clear();
            self.studio.idea = "Turn this insight into a standalone original post".into();
        }
        self.studio.notes = format!("@{author}: {}", post.text.trim());
        if !seed_draft.trim().is_empty() && !termy_x::trends_desk::reply_needs_a_take(seed_draft) {
            self.studio.editor = ReplyEditor::new(seed_draft.trim());
        }
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = "Loaded into Create Post. Click Draft 3 Angles or edit freely.".into();
        self.surface = Surface::PostStudio;
        self.field = Some(Field::StudioBody);
        cx.notify();
    }

    pub(crate) fn open_studio_from_playbook(
        &mut self,
        step_index: u8,
        title: &str,
        summary: &str,
        cx: &mut Context<Self>,
    ) {
        if self.studio.topic.trim().is_empty() {
            self.studio.topic = self.settings.focus.clone();
        }
        self.studio.method = if step_index <= 2 {
            PostMethod::Contrarian
        } else {
            PostMethod::DanKoe
        };
        self.studio.idea = format!("Playbook step {step_index}: {title}");
        self.studio.notes = summary.to_string();
        self.studio.quote_url.clear();
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = format!("Started a post from Playbook step {step_index}.");
        self.surface = Surface::PostStudio;
        cx.notify();
    }

    pub(crate) fn open_studio_with_text(&mut self, text: &str, tag: &str, cx: &mut Context<Self>) {
        self.studio.editor = ReplyEditor::new(text);
        self.studio.variants.clear();
        self.studio.active_variant = 0;
        if !tag.trim().is_empty() {
            self.studio.topic = tag.to_string();
        }
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = "Opened draft in Create Post for hook polish or publishing.".into();
        self.surface = Surface::PostStudio;
        self.field = Some(Field::StudioBody);
        cx.notify();
    }

    pub(crate) fn studio_generate(&mut self, mode: StudioGenMode, cx: &mut Context<Self>) {
        if self.studio.generating {
            self.studio.status = "Already drafting in Studio…".into();
            cx.notify();
            return;
        }
        let req = self.studio_request();
        let current_body = self.studio.editor.text.clone();
        if mode == StudioGenMode::Sharpen && current_body.trim().is_empty() {
            self.studio.status = "Type or draft something first before clicking Sharpen.".into();
            cx.notify();
            return;
        }
        if mode != StudioGenMode::Sharpen
            && req.topic.trim().is_empty()
            && req.idea.trim().is_empty()
            && req.notes.trim().is_empty()
        {
            self.studio.status = "Add a Topic, Idea, or Notes (or pick one from Content Map) first.".into();
            cx.notify();
            return;
        }
        let prompt = match mode {
            StudioGenMode::Angles => studio_post_prompt(&req),
            StudioGenMode::Hooks => studio_hooks_pack_prompt(&req),
            StudioGenMode::Sharpen => studio_sharpen_prompt(
                &current_body,
                self.studio.method,
                self.studio.method.is_thread(),
                &self.studio.tone,
            ),
        };
        let (provider, config) = self.apply_provider_config();
        let grok_model = termy_x::trends_desk::provider_model(&self.settings.take_provider);
        self.studio.generation = self.studio.generation.wrapping_add(1);
        let seq = self.studio.generation;
        self.studio.generating = true;
        self.studio.confirm_publish = false;
        let who = termy_x::trends_desk::provider_label(&self.settings.take_provider);
        self.studio.status = format!("Drafting with {who}…");
        let is_thread = self.studio.method.is_thread() && mode != StudioGenMode::Hooks;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _model = termy_x::trends_desk::bind_grok_model(grok_model);
                    let limit = if provider == TakeProvider::Grok {
                        termy_x::trends_desk::GROK_TAKE_TIMEOUT
                    } else {
                        termy_x::trends_desk::HERMES_TAKE_TIMEOUT
                    };
                    let http = termy_x::io::UreqHttp::with_timeout(limit);
                    let job = format!("studio-{seq}");
                    run_plain_prompt_with_provider(provider, &config, &http, &prompt, &job)
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                if desk.studio.generation != seq {
                    return;
                }
                desk.studio.generating = false;
                match result {
                    Ok(raw) => {
                        if is_thread {
                            let parts = split_thread_parts(&raw);
                            let joined = if parts.is_empty() {
                                raw.trim().to_string()
                            } else {
                                parts.join("\n---\n")
                            };
                            desk.studio.variants = vec![joined.clone()];
                            desk.studio.active_variant = 0;
                            desk.studio.editor = ReplyEditor::new(&joined);
                            desk.studio.status = format!("Drafted {}-part thread with {who}. Review & edit before publishing.", parts.len().max(1));
                        } else {
                            let variants = parse_studio_variants(&raw);
                            if let Some(first) = variants.first().cloned() {
                                desk.studio.variants = variants;
                                desk.studio.active_variant = 0;
                                desk.studio.editor = ReplyEditor::new(&first);
                                desk.studio.status = format!("Drafted {} opening angles with {who}. Pick & refine your favorite.", desk.studio.variants.len());
                            } else {
                                desk.studio.status = format!("{who} returned blank text. Try another method or topic.");
                            }
                        }
                    }
                    Err(error) => {
                        desk.studio.status = termy_x::trends_desk::redact_log(&error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn studio_save_draft(&mut self, cx: &mut Context<Self>) {
        let body = self.studio.editor.text.trim().to_string();
        if body.is_empty() {
            self.studio.status = "Write or draft a post first before saving.".into();
            cx.notify();
            return;
        }
        let path = termy_x::trends_desk::drafts_file(&self.data_root);
        if !self.writable || within_termy_x_config(&path) {
            self.studio.status = "Drafts folder is read-only; nothing saved.".into();
            cx.notify();
            return;
        }
        let label = if !self.studio.topic.trim().is_empty() && !self.studio.subtopic.trim().is_empty() {
            format!("Studio · {} › {}", self.studio.topic.trim(), self.studio.subtopic.trim())
        } else {
            format!("Studio · {}", self.studio.method.label())
        };
        let draft = termy_x::model::Draft {
            id: termy_x::drafts::new_id(),
            text: body,
            tone: Some(label),
            source: "termy-xl-studio".into(),
            created_at: termy_x::drafts::timestamp(),
            reply_to: (!self.studio.quote_url.trim().is_empty()).then(|| self.studio.quote_url.clone()),
        };
        let id = draft.id.clone();
        match termy_x::drafts::upsert_drafts(&path, vec![draft]) {
            Ok(all) => {
                self.draft_count = all.len();
                let wanted_path = format!(
                    "{} › {}",
                    self.studio.topic.trim(),
                    self.studio.subtopic.trim()
                );
                if self
                    .dk
                    .map
                    .subtopic_paths()
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case(&wanted_path))
                {
                    self.dk.map.set_tag(&id, Some(wanted_path));
                    self.save_map();
                }
                self.studio.status = "Saved to Drafts ✓".into();
                self.action_note = "Saved Studio post to Drafts.".into();
            }
            Err(error) => {
                self.studio.status = format!("Could not save draft: {error}");
            }
        }
        cx.notify();
    }

    pub(crate) fn studio_pick_images(&mut self, cx: &mut Context<Self>) {
        if self.studio.picking_media {
            return;
        }
        self.studio.picking_media = true;
        self.studio.status = "Pick up to 4 images (JPG/PNG/GIF/WEBP)…".into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let paths = cx
                .background_executor()
                .spawn(async move {
                    rfd::FileDialog::new()
                        .set_title("Attach images to post")
                        .add_filter("Images", &["jpg", "jpeg", "png", "gif", "webp"])
                        .pick_files()
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.studio.picking_media = false;
                if !paths.is_empty() {
                    desk.studio.media = paths.into_iter().take(4).collect();
                    desk.studio.status = format!(
                        "Attached {} image(s). Ready when you publish.",
                        desk.studio.media.len()
                    );
                } else {
                    desk.studio.status = "Image picker cancelled.".into();
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn studio_publish_click(&mut self, cx: &mut Context<Self>) {
        if self.studio.publishing {
            self.studio.status = "Publishing in progress…".into();
            cx.notify();
            return;
        }
        let body = self.studio.editor.text.trim().to_string();
        let is_thread = self.studio.method.is_thread()
            || body.lines().any(|line| line.trim() == "---");
        let quality = analyze_post_quality(&body, is_thread);
        if body.is_empty() {
            self.studio.status = "Write a post before publishing. Nothing was posted.".into();
            self.studio.confirm_publish = false;
            cx.notify();
            return;
        }
        if quality.over_limit {
            self.studio.status = format!(
                "Part exceeds 280 weighted chars ({}/280). Trim or add a --- break before publishing.",
                quality.max_part_chars
            );
            self.studio.confirm_publish = false;
            cx.notify();
            return;
        }
        if !self.studio.confirm_publish {
            self.studio.confirm_publish = true;
            self.studio.status = if quality.has_brackets {
                "Notice: [bracketed] text detected! Replace placeholders or click 'Confirm Publish Now' if intentional.".into()
            } else if is_thread {
                format!("Ready to post a {}-part thread to X. Click 'Confirm Publish Now' to send.", quality.parts)
            } else {
                "Ready to post to X via OpenCLI. Click 'Confirm Publish Now' to send live.".into()
            };
            cx.notify();
            return;
        }
        self.studio.confirm_publish = false;
        self.studio.publishing = true;
        self.studio.published_url = None;
        self.studio.status = "Publishing to X via OpenCLI…".into();
        let parts = if is_thread {
            split_thread_parts(&body)
        } else {
            vec![body]
        };
        let media = self.studio.media.clone();
        let bin = self.config.opencli_bin.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    post_tweet_opencli(&bin, &termy_x::io::SystemRunner, &parts, &media)
                })
                .await;
            let _ = this.update(cx, |desk, cx| {
                desk.studio.publishing = false;
                match result {
                    Ok(receipt) => {
                        let url = termy_x::trends_desk::reply_link(&receipt);
                        desk.studio.published_url = url.clone();
                        desk.studio.status = match url {
                            Some(link) => format!("Posted ✓ {link}"),
                            None => "Posted ✓".into(),
                        };
                        desk.action_note = desk.studio.status.clone();
                    }
                    Err(error) => {
                        desk.studio.status = format!("Publish failed: {error}");
                        desk.action_note = desk.studio.status.clone();
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn studio_body_key(
        &mut self,
        key: &str,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        let command = mods.control || mods.platform;
        if command && key == "a" {
            self.studio.editor.select_all();
        } else if command && key == "c" {
            self.copy_text(&self.studio.editor.copy_text(), cx);
            self.studio.status = termy_x::trends_desk::copied_mark().into();
            cx.notify();
            return;
        } else if command && key == "x" {
            let cut = self.studio.editor.cut();
            if !cut.is_empty() {
                self.copy_text(&cut, cx);
                self.studio.status = termy_x::trends_desk::copied_mark().into();
            }
            self.studio.confirm_publish = false;
        } else if command && key == "v" {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                self.studio.editor.paste(text.as_ref());
                self.studio.confirm_publish = false;
            }
        } else if command && key == "z" {
            self.studio.editor.undo();
            self.studio.confirm_publish = false;
        } else if key == "backspace" && command {
            self.studio.editor.delete_word_backward();
            self.studio.confirm_publish = false;
        } else if key == "backspace" {
            self.studio.editor.backspace();
            self.studio.confirm_publish = false;
        } else if key == "delete" {
            self.studio.editor.delete();
            self.studio.confirm_publish = false;
        } else if let Some(motion) = studio_motion(key, command) {
            let lines = self.studio.layout.lines_for(&self.studio.editor.text);
            self.studio.editor.move_in(&lines, motion, mods.shift);
            cx.notify();
            return;
        } else if key == "enter" {
            self.studio.editor.insert("\n");
            self.studio.confirm_publish = false;
        } else if let Some(ch) = event.keystroke.key_char.as_deref()
            && !command
            && !ch.is_empty()
        {
            self.studio.editor.insert(ch);
            self.studio.confirm_publish = false;
        } else {
            return;
        }
        cx.notify();
    }

    pub(crate) fn studio_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let s = &self.studio;
        let is_thread = s.method.is_thread()
            || s.editor.text.lines().any(|line| line.trim() == "---");
        let quality: StudioQuality = analyze_post_quality(&s.editor.text, is_thread);
        let caret = s.editor.caret;
        let editing_body = self.field == Some(Field::StudioBody);

        let mut method_row = div().flex().flex_wrap().gap(px(6.0));
        for method in PostMethod::ALL {
            let active = s.method == method;
            method_row = method_row.child(button(
                SharedString::from(format!("studio-method-{}", method.id())),
                method.label(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.method = method;
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ));
        }

        let mut tone_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for tone in ["Smart", "Spicy", "Funny", "Supportive"] {
            let active = s.tone.eq_ignore_ascii_case(tone);
            tone_row = tone_row.child(button(
                SharedString::from(format!("studio-tone-{tone}")),
                tone,
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.tone = tone.into();
                    cx.notify();
                }),
            ));
        }
        tone_row = tone_row
            .child(button(
                "studio-format-prev",
                "‹",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.format_id = cycle_format_id(this.studio.format_id, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-format-next",
                format_row_label(s.format_id),
                s.format_id.is_some(),
                cx.listener(|this, _, _, cx| {
                    this.studio.format_id = cycle_format_id(this.studio.format_id, 1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-hook-prev",
                "‹",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-hook-next",
                hook_row_label(s.hook_id),
                s.hook_id.is_some(),
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, 1);
                    cx.notify();
                }),
            ));

        let gen_row = div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(button(
                "studio-gen-angles",
                if s.generating {
                    "Drafting…"
                } else if s.method.is_thread() {
                    "Draft Thread"
                } else {
                    "Draft 3 Angles"
                },
                true,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Angles, cx);
                }),
            ))
            .child(button(
                "studio-gen-hooks",
                "3 Hooks Only",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Hooks, cx);
                }),
            ))
            .child(button(
                "studio-gen-sharpen",
                "Sharpen Draft",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Sharpen, cx);
                }),
            ))
            .child(button(
                "studio-insert-sep",
                "+ --- Thread Split",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor.insert("\n---\n");
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-clear",
                "Clear",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor = ReplyEditor::new("");
                    this.studio.variants.clear();
                    this.studio.media.clear();
                    this.studio.quote_url.clear();
                    this.studio.confirm_publish = false;
                    this.studio.published_url = None;
                    this.studio.status = "Cleared Studio editor.".into();
                    cx.notify();
                }),
            ));

        let mut variant_bar = div().flex().flex_wrap().gap(px(6.0));
        if s.variants.len() > 1 {
            for (idx, _v) in s.variants.iter().enumerate() {
                variant_bar = variant_bar.child(button(
                    SharedString::from(format!("studio-var-{idx}")),
                    format!("Angle {}", idx + 1),
                    s.active_variant == idx,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(chosen) = this.studio.variants.get(idx).cloned() {
                            this.studio.active_variant = idx;
                            this.studio.editor = ReplyEditor::new(&chosen);
                            this.studio.confirm_publish = false;
                            cx.notify();
                        }
                    }),
                ));
            }
        }

        let editor_box = div()
            .id("desk-studio-body")
            .w_full()
            .min_w(px(0.0))
            .min_h(px(120.0))
            .px(px(12.0))
            .py(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_INPUT))
            .border_1()
            .border_color(rgb(if editing_body { AC_CYAN } else { BD_FOCUS }))
            .cursor_text()
            .child(if s.editor.text.is_empty() && !editing_body {
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(TX_MUTED))
                    .child("Click here to write your X post, or press 'Draft 3 Angles' above…")
                    .into_any_element()
            } else {
                self.studio_body_canvas(&s.editor.text, &caret, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.field = Some(Field::StudioBody);
                    this.focus_root_after_click(window, cx);
                    let index = this
                        .studio
                        .layout
                        .hit(&this.studio.editor.text, event.position.x.into(), event.position.y.into());
                    let lines = this.studio.layout.lines_for(&this.studio.editor.text);
                    this.studio
                        .editor
                        .click_index(&lines, index, event.click_count.max(1), event.modifiers.shift);
                    this.studio.dragging = event.click_count <= 1 && !event.modifiers.shift;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.studio.dragging && event.pressed_button == Some(MouseButton::Left) {
                    let index = this.studio.layout.hit(
                        &this.studio.editor.text,
                        event.position.x.into(),
                        event.position.y.into(),
                    );
                    this.studio.editor.drag_index(index);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseUpEvent, _, cx| {
                    if this.studio.dragging {
                        this.studio.dragging = false;
                        cx.notify();
                    }
                }),
            );

        let count_line = if is_thread {
            format!(
                "Thread · {} parts · max {}/280 weighted chars · {} words opener",
                quality.parts, quality.max_part_chars, quality.words
            )
        } else {
            format!("{}/280 weighted chars · {} words", quality.max_part_chars, quality.words)
        };

        let mut coach = section_box()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if quality.over_limit || quality.has_brackets {
                                AC_ERROR
                            } else if quality.dan_koe.ready() {
                                AC_OK
                            } else {
                                AC_GOLD
                            }))
                            .child(format!(
                                "{} · {}",
                                quality.dan_koe.summary(),
                                if quality.short_opener {
                                    "Smidstrup <15w ✓"
                                } else if quality.invites_reply {
                                    "Reply spark ? ✓"
                                } else if quality.short_lines {
                                    "Clean mobile pacing ✓"
                                } else {
                                    "Tighten opening/lines"
                                }
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(if quality.over_limit { AC_ERROR } else { TX_SECONDARY }))
                            .child(count_line),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(quality.dan_koe.marks()),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(match (quality.matched_hook_id, quality.matched_hook_name) {
                        (Some(id), Some(name)) => {
                            format!("Ben Chan Hook match: #{id:02} {name} ✓")
                        }
                        _ => "Ben Chan Hook: optional — click Hook selector above to frame an opener.".into(),
                    }),
            );
        for tip in &quality.tips {
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(if tip.contains("bracketed") || tip.contains("exceeds") || tip.contains("short") {
                        AC_GOLD
                    } else {
                        TX_SECONDARY
                    }))
                    .child(format!("• {tip}")),
            );
        }

        let publish_label = if s.publishing {
            "Publishing…"
        } else if s.confirm_publish {
            "Confirm Publish Now →"
        } else if is_thread {
            "Publish Thread to X"
        } else {
            "Publish to X"
        };

        let publish_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "studio-media-pick",
                        if s.media.is_empty() {
                            "Attach Images".into()
                        } else {
                            format!("Images ({})", s.media.len())
                        },
                        !s.media.is_empty(),
                        cx.listener(|this, _, _, cx| {
                            this.studio_pick_images(cx);
                        }),
                    ))
                    .children((!s.media.is_empty()).then(|| {
                        button(
                            "studio-media-clear",
                            "Clear img",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.media.clear();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(button(
                        "studio-save-draft",
                        "Save to Drafts",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.studio_save_draft(cx);
                        }),
                    ))
                    .child(button(
                        "studio-copy",
                        "Copy",
                        false,
                        cx.listener(|this, _, _, cx| {
                            let text = this.studio.editor.text.clone();
                            this.copy_text(&text, cx);
                            this.studio.status = termy_x::trends_desk::copied_mark().into();
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(s.confirm_publish.then(|| {
                        button(
                            "studio-publish-cancel",
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.confirm_publish = false;
                                this.studio.status = "Publish cancelled. Nothing was posted.".into();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(
                        div()
                            .id("studio-publish-btn")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(rgb(if s.confirm_publish { AC_GOLD } else { AC_CYAN }))
                            .text_size(px(14.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TX_INVERSE))
                            .cursor_pointer()
                            .child(publish_label)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.studio_publish_click(cx);
                                    cx.stop_propagation();
                                }),
                            ),
                    ),
            );

        let audience_line = if self.dk.map.point_a.is_empty() && self.dk.map.point_b.is_empty() {
            "Tip: Fill Content Map (Point A → Point B) so Studio tailors every post to your audience.".to_string()
        } else {
            format!(
                "Audience: {}  →  {}",
                studio_clip(&self.dk.map.point_a, 42),
                studio_clip(&self.dk.map.point_b, 42)
            )
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_CYAN))
                    .child("Create Post · X Growth Studio"),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(audience_line),
            )
            .children((!s.status.is_empty()).then(|| {
                div()
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .bg(rgb(BG_ACTIVE))
                    .text_size(px(13.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(s.status.clone())
            }))
            .children(s.published_url.as_ref().map(|url| {
                let open_url = url.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(AC_OK))
                            .child(format!("Live: {url}")),
                    )
                    .child(button(
                        "studio-open-live",
                        "Open post",
                        false,
                        cx.listener(move |_, _, _, _| {
                            let _ = webbrowser::open(&open_url);
                        }),
                    ))
                    .into_any_element()
            }))
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("1. Idea & Angle"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(self.field_chip(
                                "studio-topic",
                                "Topic",
                                &s.topic,
                                Field::StudioTopic,
                                cx,
                            ))
                            .child(self.field_chip(
                                "studio-idea",
                                "Core idea",
                                &s.idea,
                                Field::StudioIdea,
                                cx,
                            ))
                            .child(self.field_chip(
                                "studio-notes",
                                "Proof / Notes",
                                &s.notes,
                                Field::StudioNotes,
                                cx,
                            )),
                    )
                    .children((!s.quote_url.trim().is_empty()).then(|| {
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(AC_CYAN))
                            .child(format!("Quoting / referencing: {}", s.quote_url))
                    })),
            )
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("2. X Method, Hook & Packaging"),
                    )
                    .child(method_row)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(TX_SECONDARY))
                            .whitespace_normal()
                            .child(format!(
                                "{}  |  {}",
                                s.method.short_help(),
                                studio_summary_format_tip(s.format_id)
                            )),
                    )
                    .child(tone_row)
                    .children(
                        s.hook_id
                            .and_then(hook_by_id)
                            .map(|h| {
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(AC_GOLD))
                                    .whitespace_normal()
                                    .child(format!("Hook #{:02} ({}) template: {}", h.id, h.name, h.template))
                            }),
                    )
                    .children(
                        s.format_id
                            .and_then(format_by_id)
                            .map(|f| {
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(AC_CYAN))
                                    .whitespace_normal()
                                    .child(format!("Wiz Format #{:02} ({}): {}", f.id, f.name, f.shape))
                            }),
                    )
                    .child(gen_row),
            )
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("3. Edit, Check & Publish"),
                    )
                    .child(variant_bar)
                    .child(editor_box)
                    .child(coach)
                    .child(publish_row),
            )
            .into_any_element()
    }

    pub fn is_focused(&self, window: &gpui_kit::Window) -> bool {
        self.focus_handle.is_focused(window) || self.search_focus.is_focused(window)
    }

    pub fn owns_edit_keys(&self) -> bool {
        self.field.is_some()
            || self.popout.as_ref().is_some_and(|pop| pop.open)
            || (self.surface == Surface::Draft
                && self
                    .list_pick
                    .as_deref()
                    .is_some_and(|pick| pick.starts_with("draft:")))
    }

    pub(crate) fn active_field_value(&self, field: Field) -> Option<&str> {
        Some(match field {
            Field::Focus => &self.focus_text,
            Field::ReplyAs => &self.settings.reply_as,
            Field::Filter => &self.filter_text,
            Field::TopicName => &self.topic_name,
            Field::TopicDesc => &self.topic_desc,
            Field::Draft => &self.draft_text,
            Field::DailyAt => &self.settings.daily_at,
            Field::AiBase => &self.ai_base_text,
            Field::AiModel => &self.ai_model_text,
            Field::AiKey => &self.ai_key_text,
            Field::HermesBase => &self.hermes_base_text,
            Field::HermesModel => &self.hermes_model_text,
            Field::HermesKey => &self.hermes_key_text,
            Field::CustomBase => &self.settings.custom_base,
            Field::CustomModel => &self.settings.custom_model,
            Field::CustomKeyEnv => &self.settings.custom_key_env,
            Field::MapPointA => &self.dk.map.point_a,
            Field::MapPointB => &self.dk.map.point_b,
            Field::MapInput => &self.dk.input,
            Field::StudioTopic => &self.studio.topic,
            Field::StudioSubtopic => &self.studio.subtopic,
            Field::StudioIdea => &self.studio.idea,
            Field::StudioNotes => &self.studio.notes,
            Field::StudioBody => return None,
        })
    }

    pub(crate) fn active_field_mut(&mut self, field: Field) -> Option<&mut String> {
        Some(match field {
            Field::Focus => &mut self.focus_text,
            Field::ReplyAs => &mut self.settings.reply_as,
            Field::Filter => &mut self.filter_text,
            Field::TopicName => &mut self.topic_name,
            Field::TopicDesc => &mut self.topic_desc,
            Field::Draft => &mut self.draft_text,
            Field::DailyAt => &mut self.settings.daily_at,
            Field::AiBase => &mut self.ai_base_text,
            Field::AiModel => &mut self.ai_model_text,
            Field::AiKey => &mut self.ai_key_text,
            Field::HermesBase => &mut self.hermes_base_text,
            Field::HermesModel => &mut self.hermes_model_text,
            Field::HermesKey => &mut self.hermes_key_text,
            Field::CustomBase => &mut self.settings.custom_base,
            Field::CustomModel => &mut self.settings.custom_model,
            Field::CustomKeyEnv => &mut self.settings.custom_key_env,
            Field::MapPointA => &mut self.dk.map.point_a,
            Field::MapPointB => &mut self.dk.map.point_b,
            Field::MapInput => &mut self.dk.input,
            Field::StudioTopic => &mut self.studio.topic,
            Field::StudioSubtopic => &mut self.studio.subtopic,
            Field::StudioIdea => &mut self.studio.idea,
            Field::StudioNotes => &mut self.studio.notes,
            Field::StudioBody => return None,
        })
    }

    pub fn paste_active_text(&mut self, text: &str) {
        if self.field == Some(Field::StudioBody) {
            self.studio.editor.paste(text);
            self.studio.confirm_publish = false;
            return;
        }
        if let Some(field) = self.field
            && let Some(target) = self.active_field_mut(field)
        {
            let clean: String = text.chars().filter(|ch| *ch != '\r' && *ch != '\n').collect();
            let cap: usize = if matches!(
                field,
                Field::StudioIdea | Field::StudioNotes | Field::StudioTopic
            ) {
                1000
            } else {
                240
            };
            let take = cap.saturating_sub(target.chars().count());
            target.extend(clean.chars().take(take));
            self.after_field_edit(field);
            return;
        }
        if self.popout.as_ref().is_some_and(|pop| pop.open) {
            if let Some(mut editor) = self.reply_edit.clone() {
                editor.paste(text);
                let next = editor.text.clone();
                self.pop_caret = editor.caret;
                if let Some(pop) = self.popout.as_mut() {
                    pop.draft = next.clone();
                    let id = pop.card_id.clone();
                    self.card_replies.insert(
                        id,
                        termy_x::trends_desk::ReplyPhase::Editing { text: next },
                    );
                }
                self.reply_edit = Some(editor);
            }
        } else if self.surface == Surface::Draft
            && let Some(mut editor) = self.reply_edit.clone()
        {
            editor.paste(text);
            self.draft_text = editor.text.clone();
            self.reply_edit = Some(editor);
        }
    }

    pub fn active_copy_text(&self) -> Option<String> {
        if self.field == Some(Field::StudioBody) {
            return Some(self.studio.editor.copy_text());
        }
        if let Some(field) = self.field {
            return self.active_field_value(field).map(str::to_string);
        }
        if self.popout.as_ref().is_some_and(|pop| pop.open) {
            return self
                .reply_edit
                .as_ref()
                .map(|editor| editor.copy_text())
                .or_else(|| self.popout.as_ref().map(|pop| pop.draft.clone()));
        }
        if self.surface == Surface::Draft {
            return self
                .reply_edit
                .as_ref()
                .map(|editor| editor.copy_text())
                .or_else(|| (!self.draft_text.is_empty()).then(|| self.draft_text.clone()));
        }
        None
    }

    pub fn select_all_active(&mut self) {
        if self.field == Some(Field::StudioBody) {
            self.studio.editor.select_all();
        } else if self.popout.as_ref().is_some_and(|pop| pop.open)
            || self.surface == Surface::Draft
        {
            if let Some(mut editor) = self.reply_edit.clone() {
                editor.select_all();
                self.reply_edit = Some(editor);
            }
        }
    }

    pub(crate) fn edit_active_field_key(
        &mut self,
        field: Field,
        key: &str,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if field == Field::StudioBody {
            self.studio_body_key(key, event, cx);
            return true;
        }
        let mods = &event.keystroke.modifiers;
        let command = mods.control || mods.platform;
        if command && key == "v" {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                self.paste_active_text(text.as_ref());
            }
            cx.stop_propagation();
            cx.notify();
            return true;
        }
        if command && key == "c" {
            if let Some(text) = self.active_field_value(field).map(str::to_string) {
                self.copy_text(&text, cx);
                self.action_note = termy_x::trends_desk::copied_mark().into();
            }
            cx.stop_propagation();
            cx.notify();
            return true;
        }
        if command || key == "enter" {
            return false;
        }
        let Some(target) = self.active_field_mut(field) else {
            return false;
        };
        let cap: usize = if matches!(
            field,
            Field::StudioIdea | Field::StudioNotes | Field::StudioTopic
        ) {
            1000
        } else {
            240
        };
        if key == "backspace" {
            target.pop();
        } else if let Some(ch) = event.keystroke.key_char.as_deref()
            && !ch.is_empty()
            && ch.chars().all(|item| item != '\u{7f}')
        {
            if target.chars().count() < cap {
                target.push_str(ch);
            }
        } else {
            return false;
        }
        self.after_field_edit(field);
        cx.stop_propagation();
        cx.notify();
        true
    }

    pub(crate) fn sync_handle_from_opencli(&mut self, cx: &mut Context<Self>) {
        self.action_note = "Checking connected @handle via OpenCLI…".into();
        let bin = self.config.opencli_bin.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { detect_opencli_handle(&bin, &termy_x::io::SystemRunner) })
                .await;
            let _ = this.update(cx, |desk, cx| {
                match result {
                    Ok(handle) => {
                        desk.settings.reply_as = handle.clone();
                        if desk.writable {
                            let _ = desk.store.save_settings(&desk.settings);
                        }
                        desk.action_note = format!("Synced connected X handle: {handle}");
                    }
                    Err(error) => {
                        desk.action_note = format!("Could not detect @handle: {error}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
