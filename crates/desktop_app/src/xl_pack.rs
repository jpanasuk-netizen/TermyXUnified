//! Heat, filters, hit list, receipts, palette, and keys for Termy XL.
//!
//! Keys never send. Refresh only starts a search.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::{
    AppContext, ClipboardItem, Context, InteractiveElement, IntoElement, Keystroke, MouseButton,
    ParentElement, Styled, Window, div, px, rgb,
};

use crate::trends_desk::{ColumnUi, TrendsDesk, button, page_button};
use termy_x::trends_desk::{
    DeskKey, PackFile, Phase, SessionState, SourcePost, TakeTone, WINDOW_PAD, apply_filters,
    desk_key, hud_line, layout_takes, load_pack, move_selection, new_ids, page_label,
    replied_badge, save_pack,
};

/// Card ids and post URLs that are "done": already replied ("gold"), or
/// already handled with a confirmed non-empty take. Failed receipts or
/// empty/failed takes never hide posts from Reply Feed.
pub(crate) fn done_ids_urls(
    pack: &termy_x::trends_desk::PackFile,
    takes: &std::collections::HashMap<String, termy_x::trends_desk::TakeDraft>,
) -> (std::collections::HashSet<String>, std::collections::HashSet<String>) {
    let mut ids = std::collections::HashSet::new();
    let mut urls = std::collections::HashSet::new();
    for mark in &pack.receipts {
        if mark.status == "confirmed" {
            ids.insert(mark.card_id.clone());
            if !mark.url.trim().is_empty() {
                urls.insert(mark.url.clone());
            }
        }
    }
    for (id, take) in takes {
        if take.source != "pending" && !take.text.trim().is_empty() {
            ids.insert(id.clone());
        }
    }
    for (id, take) in &pack.current_takes {
        if !take.text.trim().is_empty() {
            ids.insert(id.clone());
        }
    }
    for (id, hist) in &pack.takes {
        if hist.iter().any(|t| !t.text.trim().is_empty()) {
            ids.insert(id.clone());
        }
    }
    (ids, urls)
}

impl TrendsDesk {
    pub(crate) fn load_pack_file(&self) -> PackFile {
        load_pack(&self.data_root)
    }

    pub(crate) fn save_pack_file(&self) {
        if self.writable {
            let _ = save_pack(&self.data_root, &self.pack);
            termy_x::trends_desk::db::sync_replied(&self.data_root, &self.pack.receipts);
        }
    }

    /// Move done cards out of a column into History, so a Refresh shows fresh
    /// content to reply to. "Done" = already confirmed ("gold"), or already
    /// handled with a non-empty take. Called before start_run.
    pub(crate) fn archive_replied_cards(&mut self, topic_id: &str) {
        let (done_ids, done_urls) = done_ids_urls(&self.pack, &self.takes);
        let focus = self.settings.focus.clone();
        let mut done = Vec::new();
        let mut query = String::new();
        if let Some(column) = self
            .columns
            .iter_mut()
            .find(|column| column.topic.id == topic_id)
        {
            let (moved, kept): (Vec<_>, Vec<_>) =
                std::mem::take(&mut column.view.posts)
                    .into_iter()
                    .partition(|post| {
                        done_ids.contains(&post.id) || done_urls.contains(&post.url)
                    });
            column.view.posts = kept;
            done = moved;
            query = column.topic.desc.clone();
        }
        if done.is_empty() {
            return;
        }
        let now = termy_x::time::unix_now();
        for post in &done {
            termy_x::trends_desk::db::save_archived(&self.data_root, topic_id, post, now);
        }
        self.history.insert(
            0,
            termy_x::trends_desk::StoredReport {
                file: format!("done-archive-{topic_id}-{now}"),
                topic_id: topic_id.to_string(),
                fetched_at_unix: now,
                query,
                focus,
                markdown: "Confirmed replies and handled cards moved to History on Refresh."
                    .to_string(),
                posts: done,
            },
        );
    }

    pub(crate) fn now_unix() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    pub(crate) fn visible_posts<'a>(&self, column: &'a ColumnUi) -> Vec<&'a SourcePost> {
        let matched = termy_x::trends_desk::filter_posts(&column.view.posts, &self.filter_text);
        let mut rows = apply_filters(&matched, &self.pack.filters, Self::now_unix());
        if self.pack.sort_heat {
            let order = termy_x::trends_desk::sort_by_heat(&rows, Self::now_unix());
            rows.sort_by_key(|post| {
                order
                    .iter()
                    .position(|id| id == &post.id)
                    .unwrap_or(usize::MAX)
            });
        }
        rows
    }

    pub(crate) fn hud(&self) -> String {
        let (sent_today, sent_total) =
            termy_x::trends_desk::sent_today_and_total(&self.pack.receipts, Self::now_unix());
        let drafts =
            termy_x::drafts::load_drafts(&termy_x::trends_desk::drafts_file(&self.data_root)).len();
        let line = hud_line(
            sent_today,
            self.pack.reply_goal,
            sent_total,
            drafts,
            &self.settings.take_provider,
            self.pack.last_refresh,
            termy_x::trends_desk::local_offset_secs(Self::now_unix()),
        );
        let offset = termy_x::trends_desk::local_offset_secs(Self::now_unix());
        let next = termy_x::trends_desk::next_refresh_text(
            self.pack.last_refresh,
            Self::now_unix(),
            self.pack.refresh_on,
            self.pack.refresh_minutes,
            offset,
        );
        format!("{line} · {next}")
    }

    pub(crate) fn heat_for(&self, post: &SourcePost) -> Option<String> {
        termy_x::trends_desk::heat_badge(post, Self::now_unix())
    }

    pub(crate) fn badge_for(&self, id: &str) -> Option<String> {
        replied_badge(&self.pack.receipts, id)
    }

    pub(crate) fn new_count(&self, topic: &str, ids: &[String]) -> usize {
        match self.pack.seen.get(topic) {
            Some(seen) if !seen.is_empty() => new_ids(seen, ids).len(),
            _ => 0,
        }
    }

    pub(crate) fn toggle_star(&mut self, id: &str) {
        let found = self.all_posts().find(|post| post.id == id).cloned();
        if let Some(index) = self.pack.hits.iter().position(|hit| hit.id == id) {
            self.pack.hits.remove(index);
        } else if let Some(post) = found {
            self.pack.hits.push(termy_x::trends_desk::HitItem {
                id: post.id.clone(),
                url: post.url.clone(),
                author: post.author.clone(),
                text: post.text.clone(),
                note: String::new(),
            });
        }
        self.save_pack_file();
    }

    pub(crate) fn pack_key(
        &mut self,
        key: &str,
        ctrl: bool,
        shift: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.palette {
            if key == "escape" || (ctrl && key == "k") {
                self.palette = false;
            } else if key == "backspace" {
                self.palette_query.pop();
            } else if ctrl && key == "v" {
                self.palette_paste(cx);
            } else if key == "enter" {
                self.palette_enter(cx);
            }
            cx.notify();
            return true;
        }
        if self.surface != termy_x::trends_desk::Surface::Columns || self.field.is_some() {
            return false;
        }
        if ctrl && key == "v" && self.paste_link_key(cx) {
            return true;
        }
        match desk_key(key, ctrl, shift) {
            DeskKey::Palette => self.palette = true,
            DeskKey::Page(delta) => self.turn_subject(delta),
            DeskKey::Select(delta) => {
                let ids = self.page_ids();
                self.selected = move_selection(&ids, self.selected.as_deref(), delta);
            }
            DeskKey::Draft => {
                if let Some(id) = self.selected_take() {
                    self.draft_take_for(id, cx);
                }
            }
            DeskKey::Reply => {
                if let Some(id) = self.selected_take() {
                    self.draft_take_for(id, cx);
                }
            }
            DeskKey::Open => {
                if let Some(id) = self.selected_take() {
                    self.show_thread(&id);
                } else {
                    self.action_note = "No card selected.".into();
                }
            }
            DeskKey::Star => {
                if let Some(id) = self.selected_take() {
                    self.toggle_star(&id);
                    let starred = self.pack.hits.iter().any(|hit| hit.id == id);
                    self.action_note = if starred {
                        "Starred.".into()
                    } else {
                        "Unstarred.".into()
                    };
                }
            }
            DeskKey::Unbound => return false,
        }
        cx.notify();
        true
    }

    pub(crate) fn selected_take(&self) -> Option<String> {
        self.selected
            .as_deref()
            .and_then(|id| id.strip_prefix("take:"))
            .map(str::to_string)
    }

    pub(crate) fn note_key(&mut self, keystroke: &Keystroke) {
        if !self.palette {
            return;
        }
        if let Some(ch) = keystroke.key_char.as_deref()
            && !keystroke.modifiers.control
            && !keystroke.modifiers.platform
            && !ch.is_empty()
        {
            self.palette_query.push_str(ch);
        }
    }

    pub(crate) fn palette_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let query = self.palette_query.to_lowercase();
        let mut list = div()
            .id("desk-palette")
            .absolute()
            .top(px(64.0))
            .left(px(80.0))
            .right(px(80.0))
            .p(px(12.0))
            .rounded(px(12.0))
            .bg(rgb(0x10141c))
            .border_1()
            .border_color(rgb(0xffd60a))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| cx.stop_propagation()),
            )
            .child(format!(
                "Command · {}",
                if query.is_empty() {
                    "type to filter".into()
                } else {
                    self.palette_query.clone()
                }
            ));
        let mut rows = vec![
            ("studio".into(), "Create Post · X Growth Studio".into()),
            ("hits".into(), "Hit List".into()),
            ("receipts".into(), "Receipts".into()),
            ("heat".into(), "Sort by heat".into()),
            (
                "goal".into(),
                format!(
                    "Daily reply goal: {} (click to change)",
                    termy_x::trends_desk::reply_goal_or_default(self.pack.reply_goal)
                ),
            ),
            ("openlink".into(), "Open post link from clipboard".into()),
            ("termy".into(), "Termy areas".into()),
        ];
        if termy_x::trends_desk::parse_status_ref(&self.palette_query).is_some() {
            rows.insert(
                0,
                (
                    format!("link:{}", self.palette_query),
                    "Open the post link you pasted".into(),
                ),
            );
        }
        for column in &self.columns {
            rows.push((
                format!("subject:{}", column.topic.id),
                column.topic.name.clone(),
            ));
        }
        for tone in TakeTone::all() {
            rows.push((
                format!("tone:{}", tone.label()),
                format!("Tone {}", tone.label()),
            ));
        }
        for (id, label) in rows {
            let link_row = id.starts_with("link:");
            if !link_row && !query.is_empty() && !label.to_lowercase().contains(&query) {
                continue;
            }
            let action = id.clone();
            list = list.child(button(
                format!("desk-pal-{id}"),
                label,
                false,
                cx.listener(move |this, _, _, cx| {
                    this.run_palette_cx(&action, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ));
        }
        list.into_any_element()
    }

    pub(crate) fn run_palette(&mut self, action: &str) {
        self.palette = false;
        self.palette_query.clear();
        if let Some(id) = action.strip_prefix("subject:") {
            self.settings.subject_id = id.to_string();
            self.board = "subject".into();
            self.save_pack_file();
            if self.writable {
                let _ = self.store.save_settings(&self.settings);
            }
        } else if let Some(name) = action.strip_prefix("tone:") {
            self.pack.tone = name.to_lowercase();
            self.save_pack_file();
        } else {
            match action {
                "studio" => self.surface = termy_x::trends_desk::Surface::PostStudio,
                "hits" => self.board = "hits".into(),
                "receipts" => self.board = "receipts".into(),
                "termy" => self.board = "termy".into(),
                "heat" => {
                    self.pack.sort_heat = !self.pack.sort_heat;
                    self.save_pack_file();
                }
                "goal" => {
                    self.pack.reply_goal =
                        termy_x::trends_desk::next_reply_goal(self.pack.reply_goal);
                    self.save_pack_file();
                }
                _ => {}
            }
        }
    }

    pub(crate) fn special_page(&self, cx: &mut Context<Self>) -> Option<gpui_kit::AnyElement> {
        if self.board == "hits" {
            let mut list = div().flex().flex_col().gap(px(8.0)).child("Hit List");
            for hit in &self.pack.hits {
                list = list.child(format!("★ @{} · {} · {}", hit.author, hit.note, hit.url));
            }
            if self.pack.hits.is_empty() {
                list = list.child("No starred cards yet.");
            }
            list = list.child(button(
                "desk-board-back",
                "Back",
                false,
                cx.listener(|this, _, _, cx| {
                    this.board = "subject".into();
                    cx.notify();
                }),
            ));
            return Some(list.into_any_element());
        }
        if self.board == "termy" {
            let mut list = div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child("Termy areas use the existing panel, writing only in the Termy XL data folder. Sends still need a click. Image quotes stay unsupported.");
            let areas = [
                (crate::x_panel::XSection::Timeline, "Timeline"),
                (crate::x_panel::XSection::Search, "Search"),
                (crate::x_panel::XSection::Trends, "Trends"),
                (crate::x_panel::XSection::Compose, "Compose"),
                (crate::x_panel::XSection::ReplyGuy, "TermyXL"),
                (crate::x_panel::XSection::Followers, "Follow"),
                (crate::x_panel::XSection::Queue, "Receipts"),
            ];
            for (section, label) in areas {
                list = list.child(button(
                    format!("desk-x-{label}"),
                    label,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.open_x_section(section, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                ));
            }
            list = list.child(button(
                "desk-board-back-3",
                "Back",
                false,
                cx.listener(|this, _, _, cx| {
                    this.board = "subject".into();
                    cx.notify();
                }),
            ));
            return Some(list.into_any_element());
        }
        if self.board == "receipts" {
            let mut list = div().flex().flex_col().gap(px(8.0)).child("Receipts");
            let now = Self::now_unix();
            let offset = termy_x::trends_desk::local_offset_secs(now);
            for mark in &self.pack.receipts {
                let when = termy_x::trends_desk::format_clock(mark.at_unix, offset);
                list = list.child(format!("{} · {when} · {}", mark.status, mark.url));
            }
            if self.pack.receipts.is_empty() {
                list = list.child("No replies sent from Termy XL yet.");
            }
            list = list.child(button(
                "desk-board-back-2",
                "Back",
                false,
                cx.listener(|this, _, _, cx| {
                    this.board = "subject".into();
                    cx.notify();
                }),
            ));
            return Some(list.into_any_element());
        }
        None
    }

    pub(crate) fn copy_text(&self, text: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    }

    pub(crate) fn maybe_refresh(&mut self, cx: &mut Context<Self>) {
        // Only the app that holds the shared refresh lock drives OpenCLI.
        // The other app reads the shared reports.
        if !self.refresh_owner {
            return;
        }
        let now = Self::now_unix();
        if !termy_x::trends_desk::should_auto_refresh(
            self.pack.last_refresh,
            now,
            self.pack.refresh_on,
            self.pack.refresh_minutes,
            self.busy,
            self.free_halted,
        ) {
            return;
        }
        self.pack.last_refresh = Some(now);
        self.save_pack_file();
        let id = self
            .columns
            .iter()
            .find(|column| column.topic.id == self.settings.subject_id)
            .map(|column| column.topic.id.clone())
            .or_else(|| self.columns.first().map(|column| column.topic.id.clone()));
        if let Some(id) = id {
            self.archive_replied_cards(&id);
            self.start_run(std::slice::from_ref(&id), cx);
        }
    }
    pub(crate) fn open_x_section(
        &mut self,
        section: crate::x_panel::XSection,
        cx: &mut Context<Self>,
    ) {
        let root = self.data_root.clone();
        if self.x_panel.is_none() {
            self.x_panel = Some(cx.new(|cx| crate::x_panel::XPanel::new_in(cx, false, root)));
        }
        if let Some(panel) = &self.x_panel {
            panel.update(cx, |panel, cx| panel.open_section(section, cx));
        }
        self.board = "xpanel".into();
    }

    pub(crate) fn columns_view(
        &self,
        width: f32,
        _per_row: usize,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        if self.board == "xpanel" {
            if let Some(panel) = &self.x_panel {
                return div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(button(
                        "desk-x-back",
                        "Back to XL",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.board = "subject".into();
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1().min_h(px(0.0)).child(panel.clone()))
                    .into_any_element();
            }
        }
        let index = self
            .columns
            .iter()
            .position(|column| column.topic.id == self.settings.subject_id)
            .unwrap_or(0);
        if self.board == "link" {
            return self.link_page(width, cx);
        }
        if let Some(page) = self.special_page(cx) {
            return self.wrap_scroll_page(termy_x::trends_desk::PANE_BOARD, page, cx);
        }
        let Some(column) = self.columns.get(index) else {
            return div().child("No subjects yet.").into_any_element();
        };
        let subject_key = format!("subject:{}", column.topic.id);
        let subject_selected = self.selected.as_deref() == Some(subject_key.as_str());
        let all_visible = self.visible_posts(column);
        let hidden = all_visible.len().saturating_sub(self.card_window);
        let visible: Vec<_> = all_visible.into_iter().take(self.card_window).collect();
        let fresh = self.new_count(
            &column.topic.id,
            &visible
                .iter()
                .map(|post| post.id.clone())
                .collect::<Vec<_>>(),
        );
        let source_icon = if column.topic.search_source == "treg" {
            "Treg"
        } else {
            "OpenCLI"
        };
        let sort_icon = if column.topic.sort == "popular" {
            "Top"
        } else {
            "Newest"
        };
        let label = format!(
            "{} · {} · {} · {} new",
            page_label(index, self.columns.len(), &column.topic.name),
            source_icon,
            sort_icon,
            fresh
        );
        let ids: Vec<String> = visible.iter().map(|post| post.id.clone()).collect();
        let frames = layout_takes(width, &ids);
        let page =
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(WINDOW_PAD))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.selected = None;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .id("desk-subject-page")
                        .flex_1()
                        .min_h(px(0.0))
                        .w_full()
                        .rounded(px(16.0))
                        .border_1()
                        .border_color(if subject_selected {
                            rgb(0xffe56a)
                        } else {
                            rgb(0xffd60a)
                        })
                        .bg(if subject_selected {
                            rgb(0x2a2410)
                        } else {
                            rgb(0x12100a)
                        })
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .p(px(12.0))
                        .relative()
                        .pt(px(termy_x::trends_desk::PAGE_BAR_H))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.selected = None;
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgb(0x8e8e93))
                                .child(column.topic.desc.clone()),
                        )
                        .child({
                            let topic_id = column.topic.id.clone();
                            let mut list = self
                                .scroll_pane(termy_x::trends_desk::PANE_FEED, cx)
                                .flex_1()
                                .min_h(px(0.0))
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_start()
                                .gap(px(12.0));
                            if column.view.phase == Phase::Loading && visible.is_empty() {
                                list = list.child(status_row(
                                    "Loading takes…",
                                    refresh_button(topic_id.clone(), cx),
                                ));
                            } else if column.view.phase == Phase::Error && visible.is_empty() {
                                list = list.child(status_row(
                                    &column.view.banner,
                                    refresh_button(topic_id.clone(), cx),
                                ));
                            } else if visible.is_empty() {
                                list = list.child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .h(px(36.0))
                                        .child("No results yet. Search for a topic.")
                                        .child(refresh_button(topic_id.clone(), cx)),
                                );
                            }
                            if hidden > 0 {
                                list = list.child(button(
                                    "desk-show-more",
                                    format!("Show {hidden} more"),
                                    false,
                                    cx.listener(|this, _, _, cx| {
                                        this.card_window = this.card_window.saturating_add(12);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }),
                                ));
                            }
                            for (post, frame) in visible.iter().zip(frames.iter()) {
                                list =
                                    list.child(div().w(px(frame.width)).min_w(px(0.0)).child(
                                        self.tweet_card(post, &column.tags, frame.width, cx),
                                    ));
                            }
                            list
                        })
                        .child(page_bar(
                            label,
                            index,
                            &column.topic.sort,
                            &column.topic.search_source,
                            cx,
                        )),
                );
        let mut rows: Vec<gpui_kit::AnyElement> = vec![page.into_any_element()];
        if self.session.state == SessionState::Missing {
            rows.insert(
                0,
                div()
                    .mb(px(12.0))
                    .p(px(12.0))
                    .rounded(px(12.0))
                    .bg(rgb(0x3a1d1d))
                    .text_size(px(13.0))
                    .child(self.session.detail.clone())
                    .into_any_element(),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(rows)
            .into_any_element()
    }

    fn subject_column_index(&self) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.topic.id == self.settings.subject_id)
            .or_else(|| (!self.columns.is_empty()).then_some(0))
    }

    pub(crate) fn viral_is_active(&self) -> bool {
        self.subject_column_index()
            .is_some_and(|index| self.columns[index].topic.sort == "popular")
    }

    pub(crate) fn treg_is_active(&self) -> bool {
        self.subject_column_index()
            .is_some_and(|index| self.columns[index].topic.search_source == "treg")
    }

    pub(crate) fn viral_nav_button(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let active = self.viral_is_active();
        button(
            "desk-viral-search",
            if active { "Viral ✓" } else { "Viral" },
            active,
            cx.listener(|this, _, _, cx| {
                this.run_viral_search(cx);
                cx.notify();
            }),
        )
    }

    pub(crate) fn treg_nav_button(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let active = self.treg_is_active();
        button(
            "desk-treg-source",
            if active { "Treg ✓" } else { "Treg" },
            active,
            cx.listener(|this, _, _, cx| {
                this.toggle_treg_source(cx);
                cx.notify();
            }),
        )
    }

    /// Fetch the current subject's most engaged posts through the desk's
    /// existing search (OpenCLI by default), then rank what could go viral.
    /// Does not switch to Treg.
    pub(crate) fn run_viral_search(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.subject_column_index() else {
            self.action_note = "Add a subject column first.".into();
            return;
        };
        termy_x::trends_desk::apply_viral_sort(&mut self.columns[index].topic.sort);
        let topic_id = self.columns[index].topic.id.clone();
        let source = if self.columns[index].topic.search_source == "treg" {
            "Treg"
        } else {
            "OpenCLI"
        };
        self.persist_topics();
        self.surface = termy_x::trends_desk::Surface::Columns;
        self.action_note = format!(
            "{source} · most engaged posts for this topic, ranked for what could go viral."
        );
        self.start_run(std::slice::from_ref(&topic_id), cx);
    }

    /// Optional Treg provider for the current topic's existing query.
    /// A missing or rejected key is shown as an error; nothing is invented.
    /// Switching back uses the free OpenCLI path.
    pub(crate) fn toggle_treg_source(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.subject_column_index() else {
            self.action_note = "Add a subject column first.".into();
            return;
        };
        let using_treg = self.columns[index].topic.search_source == "treg";
        self.columns[index].topic.search_source = if using_treg {
            "opencli".into()
        } else {
            "treg".into()
        };
        let topic_id = self.columns[index].topic.id.clone();
        self.persist_topics();
        self.surface = termy_x::trends_desk::Surface::Columns;
        self.action_note = if using_treg {
            "OpenCLI · free Trends Desk search.".into()
        } else {
            "Treg · optional provider for this topic. If the key is missing or rejected, you will see an error. Nothing is invented.".into()
        };
        self.start_run(std::slice::from_ref(&topic_id), cx);
    }
}

fn sort_toggle(
    column_index: usize,
    current_sort: &str,
    cx: &mut Context<TrendsDesk>,
) -> gpui_kit::AnyElement {
    let next_sort = if current_sort == "popular" {
        "newest"
    } else {
        "popular"
    };
    let label = if current_sort == "popular" {
        "Top"
    } else {
        "Newest"
    };
    button(
        format!("desk-sort-toggle-{column_index}"),
        label,
        false,
        cx.listener(move |this, _, _, cx| {
            if let Some(column) = this.columns.get_mut(column_index) {
                column.topic.sort = next_sort.into();
                let query =
                    termy_x::trends_desk::search_query(&column.topic.desc, &this.settings.focus);
                let kept = column.view.posts.clone();
                let source_label = if column.topic.search_source == "treg" {
                    "Treg"
                } else {
                    "OpenCLI"
                };
                let sort_label = if column.topic.sort == "popular" {
                    "Top"
                } else {
                    "Newest"
                };
                let topic_id = column.topic.id.clone();
                column.view = termy_x::trends_desk::ColumnView {
                    phase: termy_x::trends_desk::Phase::Loading,
                    banner: format!(
                        "Refreshing {query} · {source_label} · {sort_label}. Cards below are saved."
                    ),
                    posts: kept,
                    posts_cached: true,
                    query: query.clone(),
                };
                this.start_run(std::slice::from_ref(&topic_id), cx);
            }
            cx.stop_propagation();
            cx.notify();
        }),
    )
}

fn source_toggle(
    column_index: usize,
    current_source: &str,
    cx: &mut Context<TrendsDesk>,
) -> gpui_kit::AnyElement {
    let next_source = if current_source == "treg" {
        "opencli"
    } else {
        "treg"
    };
    let is_treg = current_source == "treg";
    let label = if is_treg { "OpenCLI" } else { "Treg" };
    button(
        format!("desk-source-toggle-{column_index}"),
        label,
        is_treg,
        cx.listener(move |this, _, _, cx| {
            if let Some(column) = this.columns.get_mut(column_index) {
                column.topic.search_source = next_source.to_string();
                let topic_id = column.topic.id.clone();
                this.persist_topics();
                this.start_run(std::slice::from_ref(&topic_id), cx);
            }
            cx.stop_propagation();
            cx.notify();
        }),
    )
}

fn page_bar(
    label: String,
    col_idx: usize,
    sort: &str,
    source: &str,
    cx: &mut Context<TrendsDesk>,
) -> gpui_kit::AnyElement {
    // Painted last so a search result list cannot cover Next.
    debug_assert!(termy_x::trends_desk::next_click_reaches(
        true,
        termy_x::trends_desk::PAGE_BAR_H
    ));
    div()
        .id("desk-page-controls")
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(termy_x::trends_desk::PAGE_BAR_H))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .bg(rgb(0x12100a))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_this, _, _, cx| {
                cx.stop_propagation();
            }),
        )
        .child(page_button(
            "desk-page-prev",
            "Prev",
            cx.listener(|this, _, _, cx| {
                this.turn_subject(-1);
                cx.stop_propagation();
                cx.notify();
            }),
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .text_size(px(16.0))
                .child(label),
        )
        .child(page_button(
            "desk-page-next",
            "Next",
            cx.listener(|this, _, _, cx| {
                this.turn_subject(1);
                cx.stop_propagation();
                cx.notify();
            }),
        ))
        .child(sort_toggle(col_idx, sort, cx))
        .child(source_toggle(col_idx, source, cx))
        .into_any_element()
}

fn status_row(label: &str, action: gpui_kit::AnyElement) -> gpui_kit::AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(px(36.0))
        .child(label.to_string())
        .child(action)
        .into_any_element()
}

fn refresh_button(topic_id: String, cx: &mut Context<TrendsDesk>) -> gpui_kit::AnyElement {
    button(
        format!("desk-refresh-{topic_id}"),
        "Refresh",
        false,
        cx.listener(move |this, _, _, cx| {
            let pressed = termy_x::trends_desk::press_refresh(
                crate::trends_desk::TrendsDesk::now_unix(),
                this.busy,
                Some(topic_id.as_str()),
                this.pack.last_refresh,
            );
            if pressed.started {
                this.archive_replied_cards(&topic_id);
                this.pack.last_refresh = pressed.last_refresh;
                this.save_pack_file();
                this.start_run(std::slice::from_ref(&topic_id), cx);
            }
            cx.stop_propagation();
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::done_ids_urls;
    use std::collections::HashMap;
    use termy_x::trends_desk::{PackFile, ReplyMark, SavedTake, TakeDraft};

    #[test]
    fn done_ids_skips_failed_receipts_and_empty_or_pending_takes() {
        let mut pack = PackFile::default();
        pack.receipts.push(ReplyMark {
            card_id: "failed-card".into(),
            url: "https://x.com/a/status/1".into(),
            at_unix: 10,
            status: "failed".into(),
            text: "oops".into(),
            parent_id: "failed-card".into(),
            parent_url: String::new(),
            reply_id: String::new(),
            reply_url: String::new(),
        });
        pack.receipts.push(ReplyMark {
            card_id: "ok-card".into(),
            url: "https://x.com/a/status/2".into(),
            at_unix: 11,
            status: "confirmed".into(),
            text: "nice".into(),
            parent_id: "ok-card".into(),
            parent_url: String::new(),
            reply_id: String::new(),
            reply_url: String::new(),
        });
        pack.current_takes.insert(
            "empty-saved".into(),
            SavedTake {
                text: "   ".into(),
                provider: "agy".into(),
                tone: "Smart".into(),
            },
        );
        let mut takes = HashMap::new();
        takes.insert(
            "pending-card".into(),
            TakeDraft {
                text: "partial".into(),
                source: "pending",
                note: String::new(),
                variants: Vec::new(),
            },
        );
        takes.insert(
            "failed-take".into(),
            TakeDraft {
                text: "".into(),
                source: "agy",
                note: "error".into(),
                variants: Vec::new(),
            },
        );
        takes.insert(
            "done-take".into(),
            TakeDraft {
                text: "Real reply".into(),
                source: "agy",
                note: "ok".into(),
                variants: Vec::new(),
            },
        );
        let (ids, urls) = done_ids_urls(&pack, &takes);
        assert!(ids.contains("ok-card"));
        assert!(urls.contains("https://x.com/a/status/2"));
        assert!(ids.contains("done-take"));
        assert!(!ids.contains("failed-card"));
        assert!(!urls.contains("https://x.com/a/status/1"));
        assert!(!ids.contains("pending-card"));
        assert!(!ids.contains("failed-take"));
        assert!(!ids.contains("empty-saved"));
    }
}
