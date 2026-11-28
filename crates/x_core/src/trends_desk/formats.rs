//! Wiz's 15 content formats for X, transcribed from
//! https://x.com/wizofecom/article/2125966819995296256
//!
//! Used as a catalog the reply writer can draw on: a post briefing picks 1-3
//! format ids that fit the post and the reply is steered toward that structure.
//! A reply is short, so the format shapes how the reply is packaged, not a full
//! long-form post.

use std::cell::RefCell;

thread_local! {
    static ACTIVE_FORMAT: RefCell<Option<u8>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentFormat {
    pub id: u8,
    pub name: &'static str,
    pub category: &'static str,
    /// One-line guidance on how to shape a reply in this format.
    pub shape: &'static str,
    /// Tones this format reads best in.
    pub tones: &'static [&'static str],
}

pub const CONTENT_FORMATS: &[ContentFormat] = &[
    ContentFormat {
        id: 1,
        name: "Carousel sequence",
        category: "Visual & collections",
        shape: "a numbered step-by-step (1/ ... 2/ ...) that condenses a complex subject into one idea per beat",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 2,
        name: "Notes screenshot",
        category: "Visual & collections",
        shape: "a plain tactical breakdown that reads like a screenshot of notes: tight bullets, operating principles, no fluff",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 3,
        name: "Short listicle",
        category: "Lists",
        shape: "a short punchy list of specific recommendations, one action or insight per line",
        tones: &["smart", "funny"],
    },
    ContentFormat {
        id: 4,
        name: "Long listicle",
        category: "Lists",
        shape: "a specific outcome up top, then numbered sections that each add something new, never repeating the same advice",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 5,
        name: "Google Doc breakdown",
        category: "Visual & collections",
        shape: "a valuable process or framework laid out with clear hierarchy: a headline, then a step or table-like breakdown",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 6,
        name: "Infovisual / cheat sheet",
        category: "Visual & collections",
        shape: "a single decision tree or step-by-step system that makes a hard-to-explain process obvious in text form",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 7,
        name: "Founder story",
        category: "Story & conviction",
        shape: "a real moment: what happened, why it mattered, what you did, what you learned",
        tones: &["funny", "smart", "spicy"],
    },
    ContentFormat {
        id: 8,
        name: "Video clip",
        category: "Video",
        shape: "a strong opening line that gives a reason to watch, then the single sharpest 30-90 second idea",
        tones: &["smart", "funny"],
    },
    ContentFormat {
        id: 9,
        name: "Industry conviction",
        category: "Story & conviction",
        shape: "lead with the conviction, explain the reasoning, back it with real experience",
        tones: &["spicy", "smart"],
    },
    ContentFormat {
        id: 10,
        name: "Newsjacking",
        category: "Timely",
        shape: "name the news or trending claim, then agree-and-expand or disagree-and-explain from your own experience",
        tones: &["spicy", "smart"],
    },
    ContentFormat {
        id: 11,
        name: "Moving framework",
        category: "Visual & collections",
        shape: "a repeatable way to solve the problem, revealed step by step with arrows and labels",
        tones: &["smart", "data"],
    },
    ContentFormat {
        id: 12,
        name: "Tactical how-to",
        category: "Tactical",
        shape: "show exactly how you would execute: the tools, decisions, inputs and outputs that get the result",
        tones: &["data", "smart"],
    },
    ContentFormat {
        id: 13,
        name: "Behind the scenes",
        category: "Story & conviction",
        shape: "a look at a decision you are making now: why you changed a process, hired someone, or dropped a strategy",
        tones: &["smart", "funny"],
    },
    ContentFormat {
        id: 14,
        name: "Proof and results",
        category: "Results",
        shape: "a real result with the context of the strategy that produced it, so the number means something",
        tones: &["data", "smart"],
    },
    ContentFormat {
        id: 15,
        name: "Reddit-style screenshot",
        category: "Timely",
        shape: "name a real question people are debating, then answer or challenge it with a substantial explanation from experience",
        tones: &["spicy", "funny", "smart"],
    },
];

pub fn format_by_id(id: u8) -> Option<&'static ContentFormat> {
    CONTENT_FORMATS.iter().find(|item| item.id == id)
}

pub fn format_catalog_brief() -> String {
    CONTENT_FORMATS
        .iter()
        .map(|item| format!("{:02} {}", item.id, item.name))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn parse_format_ids(raw: &str) -> Vec<u8> {
    let mut ids = Vec::new();
    for part in raw.split(|ch: char| !ch.is_ascii_digit()) {
        if part.is_empty() {
            continue;
        }
        if let Ok(id) = part.parse::<u8>()
            && format_by_id(id).is_some()
            && !ids.contains(&id)
        {
            ids.push(id);
        }
        if ids.len() == 3 {
            break;
        }
    }
    ids
}

/// First tone this format reads well in, for a neutral default.
#[allow(dead_code)]
pub fn format_tones(item: &ContentFormat) -> &'static [&'static str] {
    item.tones
}

/// Recommend up to three formats for a post. Uses the ones the briefing
/// already picked, otherwise the tone match.
pub fn recommend_formats(tone: &str, preferred: &[u8]) -> Vec<u8> {
    let preferred: Vec<u8> = preferred
        .iter()
        .copied()
        .filter(|id| format_by_id(*id).is_some())
        .take(3)
        .collect();
    if !preferred.is_empty() {
        return preferred;
    }
    let tone = tone.trim().to_ascii_lowercase();
    let tone = match tone.as_str() {
        "savage" => "spicy".to_string(),
        other => other.to_string(),
    };
    let mut hits: Vec<u8> = CONTENT_FORMATS
        .iter()
        .filter(|item| item.tones.iter().any(|t| *t == tone))
        .map(|item| item.id)
        .take(3)
        .collect();
    if hits.is_empty() {
        hits = vec![3, 9, 10];
    }
    hits
}

pub fn next_format_id(current: Option<u8>, choices: &[u8]) -> Option<u8> {
    if choices.is_empty() {
        return None;
    }
    let Some(current) = current else {
        return Some(choices[0]);
    };
    let Some(index) = choices.iter().position(|id| *id == current) else {
        return Some(choices[0]);
    };
    Some(choices[(index + 1) % choices.len()])
}

pub fn format_prompt_line(item: &ContentFormat) -> String {
    format!(
        "Package the reply as format {:02} ({}): {}.",
        item.id, item.name, item.shape
    )
}

/// Compact format guidance for replies so multi-part formats stay under 280 chars.
pub fn reply_format_hint(item: &ContentFormat) -> String {
    format!(
        "Borrow the pacing of format {:02} ({}) inside one concise human reply — never invent stats.",
        item.id, item.name
    )
}

pub fn format_picks_msg(choice: u8, picks: &[u8]) -> String {
    let list = picks
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    format!("FORMATPICKS:{choice}:{list}")
}

pub fn parse_format_picks_msg(msg: &str) -> Option<(u8, Vec<u8>)> {
    let rest = msg.strip_prefix("FORMATPICKS:")?;
    let (choice, list) = rest.split_once(':')?;
    let choice: u8 = choice.trim().parse().ok()?;
    let picks = list
        .split(',')
        .filter_map(|part| part.trim().parse::<u8>().ok())
        .filter(|id| format_by_id(*id).is_some())
        .collect();
    Some((choice, picks))
}

pub struct FormatGuard;

impl Drop for FormatGuard {
    fn drop(&mut self) {
        ACTIVE_FORMAT.with(|slot| slot.borrow_mut().take());
    }
}

pub fn bind_take_format(id: Option<u8>) -> FormatGuard {
    ACTIVE_FORMAT.with(|slot| {
        *slot.borrow_mut() = id.filter(|id| format_by_id(*id).is_some());
    });
    FormatGuard
}

pub fn active_take_format() -> Option<&'static ContentFormat> {
    ACTIVE_FORMAT.with(|slot| slot.borrow().and_then(format_by_id))
}

/// Bind a format for this take and return the UI message with the picks.
pub fn bind_take_format_for_post(
    tone: &str,
    preferred: &[u8],
    chosen: Option<u8>,
) -> (FormatGuard, Option<String>) {
    let picks = recommend_formats(tone, preferred);
    let pick = chosen
        .filter(|id| format_by_id(*id).is_some())
        .or_else(|| picks.first().copied());
    let msg = pick.map(|id| format_picks_msg(id, &picks));
    (bind_take_format(pick), msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_has_the_fifteen_wiz_formats() {
        assert_eq!(CONTENT_FORMATS.len(), 15);
        for id in 1u8..=15 {
            assert!(format_by_id(id).is_some(), "missing format {id}");
        }
        assert_eq!(format_by_id(1).unwrap().name, "Carousel sequence");
        assert_eq!(format_by_id(15).unwrap().name, "Reddit-style screenshot");
        assert!(format_catalog_brief().contains("01 Carousel sequence"));
        assert!(format_catalog_brief().contains("15 Reddit-style screenshot"));
        assert!(format_prompt_line(format_by_id(12).unwrap()).contains("format 12"));
    }

    #[test]
    fn parse_and_recommend_formats() {
        assert_eq!(parse_format_ids("9, 10 and 12"), vec![9, 10, 12]);
        assert_eq!(parse_format_ids("99 0"), Vec::<u8>::new());
        let spicy = recommend_formats("Spicy", &[]);
        assert!(spicy.contains(&9), "spicy should offer conviction");
        assert!(spicy.len() <= 3);
        // The briefing's picks win.
        assert_eq!(recommend_formats("Funny", &[12, 4]), vec![12, 4]);
    }

    #[test]
    fn picks_round_trip_and_bind() {
        let msg = format_picks_msg(4, &[4, 12]);
        assert_eq!(parse_format_picks_msg(&msg), Some((4, vec![4, 12])));
        let (guard, note) = bind_take_format_for_post("Smart", &[6], Some(6));
        assert_eq!(active_take_format().unwrap().id, 6);
        assert!(note.is_some());
        drop(guard);
        assert!(active_take_format().is_none());
    }
}
