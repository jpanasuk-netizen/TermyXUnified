//! Post Studio: domain prompts, quality coaching, Content Map starter, and
//! provider routing for original X posts using the X growth methods.

use super::char_count;
use super::dankoe::{ContentMap, HookCheck, MapSubtopic, MapTopic, hook_check};
use super::formats::{ContentFormat, format_by_id};
use super::growth::{SHORT_POST_WORDS, invites_an_answer, word_count};
use super::viral_hooks::{VIRAL_HOOKS, ViralHook, hook_by_id, match_opening_hook};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostMethod {
    Auto,
    WizFormat,
    DanKoe,
    Contrarian,
    ShortOpener,
    WinnerRemix,
    QuoteTake,
    Thread,
}

impl PostMethod {
    pub const ALL: [Self; 8] = [
        Self::Auto,
        Self::WizFormat,
        Self::DanKoe,
        Self::Contrarian,
        Self::ShortOpener,
        Self::WinnerRemix,
        Self::QuoteTake,
        Self::Thread,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::WizFormat => "wiz",
            Self::DanKoe => "dankoe",
            Self::Contrarian => "contrarian",
            Self::ShortOpener => "short",
            Self::WinnerRemix => "remix",
            Self::QuoteTake => "quote",
            Self::Thread => "thread",
        }
    }

    pub fn from_id(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|item| item.id() == value.trim())
            .unwrap_or(Self::Auto)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Best Mix",
            Self::WizFormat => "Wiz Format",
            Self::DanKoe => "Dan Koe 6-Part",
            Self::Contrarian => "Contrarian Truth",
            Self::ShortOpener => "<15w Question",
            Self::WinnerRemix => "Winner Remix",
            Self::QuoteTake => "Quote Angle",
            Self::Thread => "Thread (3-5)",
        }
    }

    pub fn short_help(self) -> &'static str {
        match self {
            Self::Auto => "Combines your Content Map audience + strong opening hook + scannable lines.",
            Self::WizFormat => "Structures the post using your picked Wiz proven content format.",
            Self::DanKoe => "Problem or desire opener, curiosity gap, contrast flip, crisp promise, short lines.",
            Self::Contrarian => "1 sharp belief most people get wrong + concrete reasoning anyone can test.",
            Self::ShortOpener => "Smidstrup style: under 15 words or a punchy question that sparks real replies.",
            Self::WinnerRemix => "Keeps the structure/rhythm of a proven winner and rewrites it for your topic.",
            Self::QuoteTake => "Sharp commentary built to pair with a source tweet or trend link.",
            Self::Thread => "3-5 connected tweets separated by --- lines: strong hook, steps, takeaway.",
        }
    }

    pub fn is_thread(self) -> bool {
        self == Self::Thread
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StudioRequest {
    pub topic: String,
    pub subtopic: String,
    pub idea: String,
    pub point_a: String,
    pub point_b: String,
    pub notes: String,
    pub method: Option<PostMethod>,
    pub tone: String,
    pub hook_id: Option<u8>,
    pub format_id: Option<u8>,
    pub focus: String,
    pub reply_as: String,
    pub quote_url: String,
}

fn push_line(out: &mut Vec<String>, label: &str, value: &str) {
    let trimmed = value.trim();
    if !trimmed.is_empty() {
        out.push(format!("{label}: {trimmed}"));
    }
}

fn format_guide(method: PostMethod, format_id: Option<u8>) -> Option<String> {
    let picked = format_id.and_then(format_by_id);
    match (method, picked) {
        (PostMethod::WizFormat, Some(item)) => Some(format!(
            "Follow Wiz Format {:02} ({}) closely: {}",
            item.id, item.name, item.shape
        )),
        (_, Some(item)) => Some(format!(
            "Package using Format {:02} ({}): {}",
            item.id, item.name, item.shape
        )),
        (PostMethod::WizFormat, None) => format_by_id(9).map(|item| {
            format!(
                "Package as a punchy high-conviction format ({}): {}",
                item.name, item.shape
            )
        }),
        _ => None,
    }
}

fn hook_guide(hook_id: Option<u8>) -> Option<String> {
    let hook: &ViralHook = hook_id.and_then(hook_by_id)?;
    Some(format!(
        "Apply Ben Chan Hook {:02} ({} / {}): {} — adapt the opening structure naturally to this topic.",
        hook.id, hook.name, hook.category, hook.template
    ))
}

fn method_rules(method: PostMethod, is_quote: bool) -> &'static str {
    match method {
        PostMethod::Auto => {
            "Use Dan Koe's packaging: open with a sharp tension/curiosity/desire line, deliver 1 clear insight in short mobile-friendly lines, end memorably."
        }
        PostMethod::WizFormat => {
            "Use crisp scannable structure, concrete words, no fluff, and zero cliché hashtags."
        }
        PostMethod::DanKoe => {
            "Score 6/6 on Dan Koe's Hook Check: surface a real problem or desire in line 1, open a curiosity gap, include contrast (what most do vs what works), concrete specifics, clear value, and short 1-sentence paragraphs."
        }
        PostMethod::Contrarian => {
            "Challenge a widely repeated belief in this niche. Open with 1 tight contrarian claim, then give the grounded 'why' in 2-4 crisp lines."
        }
        PostMethod::ShortOpener => {
            "Follow Daniel Smidstrup's conversation rule: keep each option under 15 words OR a punchy single question/observation that begs people in the niche to answer."
        }
        PostMethod::WinnerRemix => {
            "Keep the emotional cadence, contrast, and structural hook of the reference notes while writing 100% original content on the user's topic."
        }
        PostMethod::QuoteTake => {
            "Write standalone quote-tweet commentary: add a fresh lens, missed angle, or stronger framing on the referenced post without merely summarizing it."
        }
        PostMethod::Thread => {
            "Write ONE 3-to-5 tweet thread. Tweet 1 is an irresistible standalone hook under 240 chars. Tweets 2-4 deliver numbered/clear value, each under 260 chars. Final tweet summarizes the takeaway cleanly."
        }
    }
    .trim_end_matches('.')
    .split_once("NEVER")
    .map_or_else(
        || {
            let _ = is_quote;
            match method {
                PostMethod::Auto => {
                    "Use Dan Koe packaging: open with tension/curiosity/desire in line 1, give 1 concrete insight in short scannable lines, end crisply."
                }
                PostMethod::WizFormat => {
                    "Use crisp scannable lines, concrete wording, and zero hashtag spam."
                }
                PostMethod::DanKoe => {
                    "Hit all 6 Dan Koe hook signals: problem/desire opener, curiosity gap, contrast flip, specific detail, clear promise, short readable lines."
                }
                PostMethod::Contrarian => {
                    "Lead with 1 sharp contrarian belief in line 1, then explain why most get it backwards in 2-4 crisp lines."
                }
                PostMethod::ShortOpener => {
                    "Daniel Smidstrup style: keep each option under 15 words total and invite an honest answer or debate."
                }
                PostMethod::WinnerRemix => {
                    "Mirror the winning structure/pacing from Notes, rewritten completely for the user's own topic and voice."
                }
                PostMethod::QuoteTake => {
                    "Write punchy quote-post commentary that reframes or sharpens the linked post instead of summarizing it."
                }
                PostMethod::Thread => {
                    "Write a 4-part X thread: Tweet 1 is a scroll-stopping hook, Tweets 2-3 deliver clear steps/insight, Tweet 4 is the crisp takeaway/question. Keep EVERY tweet under 260 characters."
                }
            }
        },
        |(head, _)| head,
    )
}

/// Prompt that creates 3 distinct single-post options (separated by `---`)
/// OR 1 multi-part thread (parts separated by `---`).
pub fn studio_post_prompt(req: &StudioRequest) -> String {
    let method = req.method.unwrap_or(PostMethod::Auto);
    let mut context = Vec::new();
    let tone = if req.tone.trim().is_empty() {
        "Smart"
    } else {
        req.tone.trim()
    };
    push_line(&mut context, "Author focus/niche", &req.focus);
    if !req.point_a.trim().is_empty() || !req.point_b.trim().is_empty() {
        context.push(format!(
            "Audience transformation (Point A -> Point B): {} -> {}",
            if req.point_a.trim().is_empty() {
                "where they feel stuck"
            } else {
                req.point_a.trim()
            },
            if req.point_b.trim().is_empty() {
                "where they want to get"
            } else {
                req.point_b.trim()
            }
        ));
    }
    push_line(&mut context, "Topic", &req.topic);
    push_line(&mut context, "Subtopic", &req.subtopic);
    push_line(&mut context, "Core idea", &req.idea);
    push_line(&mut context, "User notes / source post", &req.notes);
    push_line(&mut context, "Quoted URL", &req.quote_url);
    if let Some(fg) = format_guide(method, req.format_id) {
        context.push(fg);
    }
    if let Some(hg) = hook_guide(req.hook_id) {
        context.push(hg);
    }
    let rules = method_rules(method, !req.quote_url.trim().is_empty());
    let output_contract = if method == PostMethod::Thread {
        "Output ONLY the 3 to 5 tweets of ONE thread, separated by a line containing only ---. Do not label them 'Tweet 1:' or add intro text. Keep each tweet under 260 characters."
    } else if method == PostMethod::ShortOpener {
        "Write exactly 3 distinct X post options with different angles. Each MUST be under 15 words total (under 280 chars). Output ONLY the 3 posts separated by a line containing only ---. No numbering, no commentary."
    } else {
        "Write exactly 3 distinct X post variations with noticeably different opening hooks (e.g. contrarian opener, observation/contrast opener, story/lesson opener). Each MUST be under 275 characters, mobile-friendly with line breaks, natural human X voice, ZERO hashtags, ZERO invented metrics (if a personal stat would help, use [your metric] or write without fake numbers). Output ONLY the 3 posts separated by a line containing only ---."
    };

    format!(
        "Craft original X posts in a {tone} voice.\n{}\n\nMethod: {}\n{rules}\n{output_contract}",
        context.join("\n"),
        method.label()
    )
}

pub fn studio_hooks_pack_prompt(req: &StudioRequest) -> String {
    let mut bits = Vec::new();
    push_line(&mut bits, "Topic", &req.topic);
    push_line(&mut bits, "Idea", &req.idea);
    push_line(&mut bits, "Notes", &req.notes);
    push_line(&mut bits, "Point A", &req.point_a);
    push_line(&mut bits, "Point B", &req.point_b);
    let tone = if req.tone.trim().is_empty() {
        "Smart"
    } else {
        req.tone.trim()
    };
    format!(
        "Apply the Art of Packaging (3 opening hooks per idea) in a {tone} voice.\n{}\n\nWrite 3 scroll-stopping X opening lines/short posts (1-3 crisp lines each, <= 240 characters, no hashtags, no fake numbers). Make Hook 1 curiosity/contrast, Hook 2 bold truth/lesson, Hook 3 relatable question or short under-15-word punch. Output ONLY the 3 hooks separated by a line containing only ---.",
        bits.join("\n")
    )
}

pub fn studio_sharpen_prompt(
    draft: &str,
    method: PostMethod,
    is_thread: bool,
    tone: &str,
) -> String {
    let tone = if tone.trim().is_empty() { "Smart" } else { tone.trim() };
    let rule = if is_thread || method == PostMethod::Thread {
        "Tighten every tweet in this thread while preserving --- separators: cut fluff words, punch up tweet 1 hook, keep every tweet under 260 characters. Output ONLY the refined thread separated by ---."
    } else {
        "Sharpen this X post: make line 1 stop the scroll, use crisp mobile whitespace, remove filler words and hashtags, never invent stats, keep under 275 characters. Output ONLY 3 refined variations separated by a line containing only ---."
    };
    format!("Voice: {tone}\n{rule}\n\nDraft:\n{}", draft.trim())
}

fn clean_variant_block(raw: &str) -> String {
    let trimmed = raw.trim();
    let trimmed = trimmed
        .strip_prefix("```")
        .and_then(|rest| rest.find('\n').map(|idx| &rest[idx + 1..]))
        .unwrap_or(trimmed);
    let trimmed = trimmed.strip_suffix("```").unwrap_or(trimmed).trim();
    let mut lines: Vec<&str> = trimmed.lines().collect();
    if let Some(first) = lines.first().copied() {
        let lower = first.trim().to_ascii_lowercase();
        let is_prefix = lower.starts_with("option ")
            || lower.starts_with("variation ")
            || lower.starts_with("angle ")
            || lower.starts_with("hook ")
            || lower.starts_with("post ")
            || lower.starts_with("tweet ");
        if is_prefix && (first.trim().ends_with(':') || first.trim().len() <= 20) {
            lines.remove(0);
        }
    }
    let joined = lines.join("\n").trim().to_string();
    joined
}

pub fn parse_studio_variants(raw: &str) -> Vec<String> {
    let raw = raw.replace("\r\n", "\n");
    let mut parts: Vec<String> = Vec::new();
    let mut current = Vec::new();
    for line in raw.lines() {
        if line.trim() == "---" {
            let block = clean_variant_block(&current.join("\n"));
            if !block.is_empty() && !parts.iter().any(|existing| existing == &block) {
                parts.push(block);
            }
            current.clear();
        } else {
            current.push(line);
        }
    }
    let tail = clean_variant_block(&current.join("\n"));
    if !tail.is_empty() && !parts.iter().any(|existing| existing == &tail) {
        parts.push(tail);
    }
    if parts.is_empty() && !raw.trim().is_empty() {
        parts.push(clean_variant_block(&raw));
    }
    parts.into_iter().take(5).collect()
}

pub fn split_thread_parts(raw: &str) -> Vec<String> {
    let raw = raw.replace("\r\n", "\n");
    let has_sep = raw.lines().any(|line| line.trim() == "---");
    if !has_sep {
        let single = raw.trim().to_string();
        return if single.is_empty() {
            Vec::new()
        } else {
            vec![single]
        };
    }
    let mut parts = Vec::new();
    let mut cur = Vec::new();
    for line in raw.lines() {
        if line.trim() == "---" {
            let text = cur.join("\n").trim().to_string();
            if !text.is_empty() {
                parts.push(text);
            }
            cur.clear();
        } else {
            cur.push(line);
        }
    }
    let last = cur.join("\n").trim().to_string();
    if !last.is_empty() {
        parts.push(last);
    }
    parts
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioQuality {
    pub chars: usize,
    pub max_part_chars: usize,
    pub parts: usize,
    pub over_limit: bool,
    pub words: usize,
    pub short_opener: bool,
    pub invites_reply: bool,
    pub short_lines: bool,
    pub has_brackets: bool,
    pub dan_koe: HookCheck,
    pub matched_hook_id: Option<u8>,
    pub matched_hook_name: Option<&'static str>,
    pub tips: Vec<String>,
}

fn contains_placeholder_bracket(text: &str) -> bool {
    let mut start = None;
    for (idx, ch) in text.char_indices() {
        match ch {
            '[' => start = Some(idx),
            ']' => {
                if let Some(s) = start.take() {
                    if idx.saturating_sub(s) >= 3 {
                        return true;
                    }
                }
            }
            '\n' => start = None,
            _ => {}
        }
    }
    false
}

pub fn analyze_post_quality(text: &str, thread: bool) -> StudioQuality {
    let trimmed = text.trim();
    let parts_vec = if thread {
        split_thread_parts(trimmed)
    } else if trimmed.is_empty() {
        Vec::new()
    } else {
        vec![trimmed.to_string()]
    };
    let part_counts: Vec<usize> = parts_vec.iter().map(|part| char_count(part)).collect();
    let max_part_chars = part_counts.iter().copied().max().unwrap_or(0);
    let first_part = parts_vec.first().map(String::as_str).unwrap_or(trimmed);
    let chars = char_count(trimmed);
    let words = word_count(first_part);
    let short_opener = words > 0 && words <= SHORT_POST_WORDS;
    let invites_reply = invites_an_answer(trimmed);
    let dan_koe = hook_check(first_part);
    let matched = match_opening_hook(first_part);
    let line_count = trimmed
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    let short_lines = first_part.chars().count() <= 140 || line_count >= 2;
    let has_brackets = contains_placeholder_bracket(trimmed);
    let over_limit = max_part_chars > 280;

    let mut tips = Vec::new();
    if trimmed.is_empty() {
        tips.push("Pick an angle above or start typing — aim for 1 crisp idea.".into());
    } else {
        if has_brackets {
            tips.push("Replace [bracketed] placeholders with your real details before posting.".into());
        }
        if over_limit {
            if thread {
                tips.push(format!(
                    "One thread tweet is {max_part_chars}/280 chars — shorten it or add a --- break."
                ));
            } else {
                tips.push(format!(
                    "Post is {max_part_chars}/280 chars — trim filler or switch to Thread (3-5)."
                ));
            }
        }
        if !short_lines {
            tips.push("Break dense text into 2-4 short mobile lines for easier reading.".into());
        }
        if !dan_koe.ready() && !invites_reply {
            if let Some(first_missing) = dan_koe.missing().first() {
                tips.push(format!("Line 1 tip: {}", first_missing.hint()));
            }
        }
    }

    StudioQuality {
        chars,
        max_part_chars,
        parts: parts_vec.len().max(usize::from(!trimmed.is_empty())),
        over_limit,
        words,
        short_opener,
        invites_reply,
        short_lines,
        has_brackets,
        dan_koe,
        matched_hook_id: matched.map(|h| h.id),
        matched_hook_name: matched.map(|h| h.name),
        tips,
    }
}

pub fn starter_content_map(focus: &str) -> ContentMap {
    let niche = if focus.trim().is_empty() {
        "AI & Software"
    } else {
        focus.trim()
    };
    let mut map = ContentMap {
        point_a: format!("Overwhelmed by {niche} noise, guessing what to post or build next"),
        point_b: format!("Using repeatable {niche} systems, shipping faster, and attracting high-signal peers"),
        topics: vec![
            MapTopic {
                name: niche.to_string(),
                subtopics: vec![
                    MapSubtopic {
                        name: "Workflows & Systems".into(),
                        ideas: vec![
                            super::dankoe::MapIdea {
                                text: format!("The smallest daily {niche} habit that actually saves hours"),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: format!("Why most {niche} advice sounds smart but breaks in practice"),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: "My 3-step checklist before trusting any new tool".into(),
                                draft_id: None,
                            },
                        ],
                    },
                    MapSubtopic {
                        name: "Contrarian Lessons".into(),
                        ideas: vec![
                            super::dankoe::MapIdea {
                                text: "Something unpopular I learned by testing instead of reading threads".into(),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: "Stop optimizing the wrong bottleneck first".into(),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: "One question I ask every serious builder in this space".into(),
                                draft_id: None,
                            },
                        ],
                    },
                ],
            },
            MapTopic {
                name: "Building in Public".into(),
                subtopics: vec![
                    MapSubtopic {
                        name: "Shipping & Iteration".into(),
                        ideas: vec![
                            super::dankoe::MapIdea {
                                text: "A bug or mistake I hit today and how I diagnosed it".into(),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: "How I turn messy raw notes into clear outputs".into(),
                                draft_id: None,
                            },
                            super::dankoe::MapIdea {
                                text: "What actually moved the needle this week vs busywork".into(),
                                draft_id: None,
                            },
                        ],
                    },
                ],
            },
        ],
        tags: Default::default(),
    };
    let _ = &mut map;
    map
}

pub fn cycle_hook_id(current: Option<u8>, delta: i32) -> Option<u8> {
    if VIRAL_HOOKS.is_empty() {
        return None;
    }
    let ids: Vec<u8> = VIRAL_HOOKS.iter().map(|h| h.id).collect();
    match current {
        None => {
            if delta >= 0 {
                ids.first().copied()
            } else {
                ids.last().copied()
            }
        }
        Some(id) => {
            let pos = ids.iter().position(|x| *x == id)?;
            let next = pos as isize + delta as isize;
            if next < 0 || next >= ids.len() as isize {
                None
            } else {
                Some(ids[next as usize])
            }
        }
    }
}

pub fn cycle_format_id(current: Option<u8>, delta: i32) -> Option<u8> {
    let ids: Vec<u8> = super::formats::CONTENT_FORMATS.iter().map(|f| f.id).collect();
    match current {
        None => {
            if delta >= 0 {
                ids.first().copied()
            } else {
                ids.last().copied()
            }
        }
        Some(id) => {
            let pos = ids.iter().position(|x| *x == id)?;
            let next = pos as isize + delta as isize;
            if next < 0 || next >= ids.len() as isize {
                None
            } else {
                Some(ids[next as usize])
            }
        }
    }
}

pub fn format_row_label(id: Option<u8>) -> String {
    match id.and_then(format_by_id) {
        Some(item) => format!("Format {:02}: {}", item.id, item.name),
        None => "Format: Auto".into(),
    }
}

pub fn hook_row_label(id: Option<u8>) -> String {
    match id.and_then(hook_by_id) {
        Some(hook) => format!("Hook {:02}: {}", hook.id, hook.name),
        None => "Hook: Auto".into(),
    }
}

pub fn run_plain_prompt_with_provider(
    provider: super::TakeProvider,
    config: &crate::config::XConfig,
    http: &dyn crate::io::Http,
    prompt: &str,
    job_id: &str,
) -> Result<String, String> {
    let choice = match provider {
        super::TakeProvider::Free => super::TakeProvider::Hermes,
        other => other,
    };
    match choice {
        super::TakeProvider::Grok => super::grok_take::run_grok_prompt(prompt, job_id),
        super::TakeProvider::Agy => super::takes::run_agy_prompt(prompt),
        super::TakeProvider::Muse => super::takes::run_muse_prompt(prompt),
        super::TakeProvider::Hermes | super::TakeProvider::Free => {
            let mut cfg = config.clone();
            if cfg.hermes_base_url.trim().is_empty() {
                cfg.hermes_base_url = super::agents::HERMES_BASE.to_string();
            }
            super::hermes_draft::hermes_plain_prompt(&cfg, http, prompt)
        }
        super::TakeProvider::Vyce | super::TakeProvider::Custom => {
            let (env_text, yaml_text, process, user) = super::takes::load_env_sources();
            let process_ref: Vec<(&str, &str)> =
                process.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let user_ref: Vec<(&str, &str)> =
                user.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let sources = super::takes::TakeSources {
                env_text: &env_text,
                yaml_text: &yaml_text,
                process: &process_ref,
                user: &user_ref,
            };
            let auth = match choice {
                super::TakeProvider::Vyce => {
                    let mut auth = super::agents::vyce_direct_auth(
                        sources.env_text,
                        sources.yaml_text,
                        sources.process,
                        sources.user,
                    );
                    if config.ai_explicit && !config.ai_model.trim().is_empty() {
                        auth.model = config.ai_model.trim().to_string();
                    }
                    auth
                }
                _ => super::takes::custom_auth_from(config, &sources),
            };
            super::agents::vyce_complete(&auth, http, prompt)
        }
        super::TakeProvider::Treg => Err(
            "Treg only writes replies. Pick Hermes, Grok, Agy, Muse, Vyce, or Custom in Settings."
                .into(),
        ),
    }
}

pub fn studio_summary_format_tip(id: Option<u8>) -> String {
    id.and_then(format_by_id)
        .map(|f: &ContentFormat| format!("{}: {}", f.name, f.shape))
        .unwrap_or_else(|| "Auto-selects the sharpest structure for your goal.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_prompt_includes_map_hook_format_and_no_fake_numbers() {
        let req = StudioRequest {
            topic: "AI agents".into(),
            subtopic: "Workflows".into(),
            idea: "Small focused prompts beat bloated instructions".into(),
            point_a: "Prompting in circles".into(),
            point_b: "Predictable shipping".into(),
            notes: "".into(),
            method: Some(PostMethod::DanKoe),
            tone: "Spicy".into(),
            hook_id: Some(6),
            format_id: Some(9),
            focus: "AI".into(),
            reply_as: "Jasper_Black".into(),
            quote_url: "".into(),
        };
        let prompt = studio_post_prompt(&req);
        assert!(prompt.contains("Point A -> Point B"));
        assert!(prompt.contains("AI agents"));
        assert!(prompt.contains("Hook 06"));
        assert!(prompt.contains("Format 09"));
        assert!(prompt.contains("ZERO invented metrics"));
    }

    #[test]
    fn parses_three_variants_and_thread_parts() {
        let raw = "Option 1:\nFirst hook\nStill line 2\n---\nSecond angle\n---\nThird angle";
        let variants = parse_studio_variants(raw);
        assert_eq!(variants.len(), 3);
        assert_eq!(variants[0], "First hook\nStill line 2");
        assert_eq!(variants[1], "Second angle");

        let parts = split_thread_parts("Part one\n---\nPart two\n---\nPart three");
        assert_eq!(parts, vec!["Part one", "Part two", "Part three"]);
    }

    #[test]
    fn quality_flags_brackets_and_short_opener() {
        let bad = analyze_post_quality("I went from [start] to [end] today", false);
        assert!(bad.has_brackets);
        assert!(bad.short_opener);
        assert!(bad.tips.iter().any(|t| t.contains("bracketed")));

        let q = analyze_post_quality("What slows your workflow down the most right now?", false);
        assert!(q.short_opener);
        assert!(q.invites_reply);
        assert!(!q.over_limit);
    }

    #[test]
    fn treg_returns_clear_error_for_studio_prompts() {
        struct NoHttp;
        impl crate::io::Http for NoHttp {
            fn request(&self, _req: crate::io::HttpRequest) -> Result<String, String> {
                unreachable!()
            }
        }
        let err = run_plain_prompt_with_provider(
            super::super::TakeProvider::Treg,
            &crate::config::XConfig::default(),
            &NoHttp,
            "test",
            "job",
        )
        .unwrap_err();
        assert!(err.contains("Treg only writes replies"));
    }

    #[test]
    fn moved_domain_and_starter_map_invariants() {
        use super::super::domain::*;
        let morning = crate::time::parse_created_at("2026-11-11T12:00:00Z").unwrap();
        let (date, hour, minute) = chicago_stamp(morning);
        assert_eq!(date, "2026-11-11");
        assert_eq!((hour, minute), (6, 0));
        let mut settings = DeskSettings::default();
        settings.daily_at = "06:00".into();
        assert!(daily_due(morning, &settings));
        assert_eq!(VISIBLE_NAME, "Termy XL");
        let text = draft_text_from_title("### Court filing moves");
        assert!(text.starts_with("Worth watching:"));
        let args = reply_dry_run_args("https://x.com/a/status/1", &text);
        assert_eq!(args[0], "twitter");
        assert_eq!(args[1], "reply");
        let starter = starter_content_map("AI");
        assert!(!starter.point_a.is_empty());
        assert!(!starter.point_b.is_empty());
        assert!(starter.topics.len() >= 2);
    }
}
