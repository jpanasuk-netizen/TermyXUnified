//! Ben Chan's "Complete Guide To Building A Personal Brand On Twitter",
//! transcribed from https://x.com/ItsMeBenChan/status/2125982159043473712
//!
//! Nine steps, each with six actions and one action step. The desk shows them
//! as a checklist and remembers which actions you have done. Saved in the
//! Termy XL data folder only. Nothing here posts.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const PLAYBOOK_FILE: &str = "brand_playbook.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybookStep {
    pub index: u8,
    pub title: &'static str,
    pub summary: &'static str,
    pub actions: &'static [&'static str],
    pub action_step: &'static str,
}

pub const BRAND_PLAYBOOK: &[PlaybookStep] = &[
    PlaybookStep {
        index: 1,
        title: "Become the obvious choice",
        summary: "You don't need more followers, you need the few people who'll buy to think of you first.",
        actions: &[
            "Write down who you want buying from you, in one sentence.",
            "Write down the problem they already spend money on. That is the only topic you post about.",
            "Finish and save: \"If you have [problem], I'm the person who...\"",
            "Rewrite your bio so a stranger knows what you do and who it's for in five seconds.",
            "Pin a post that proves it: a result, a product, or a lesson they can use today.",
            "For 30 days, every post helps that same person with that same problem.",
        ],
        action_step: "Show someone your profile for five seconds. If they can't tell who you help, fix the bio before you write anything else.",
    },
    PlaybookStep {
        index: 2,
        title: "The law of repetition",
        summary: "Followers see only a few of your posts. By the time you're sick of saying it, they're just starting to remember it.",
        actions: &[
            "Write one belief your market disagrees with, in one plain sentence.",
            "Post that belief 3 to 5 times this week, each with a different example.",
            "Hold that belief for a full month, even when you get bored of it.",
            "When you write, start from the belief, then add a new story, number, or moment.",
            "If a belief post gets replies or saves, rewrite that example next instead of starting a new topic.",
            "Cut any line that adds a second message. One belief per post.",
        ],
        action_step: "Write the belief in one sentence, then list 3 real examples from your business that prove it. If you'd have to invent them, pick a different belief.",
    },
    PlaybookStep {
        index: 3,
        title: "Write for buyers, not bystanders",
        summary: "A post that gets likes from other people on Twitter can still get you zero customers.",
        actions: &[
            "Before you write, picture one customer and write like you're talking to them.",
            "Use the words they use for the problem, not industry language.",
            "Open with the result they want, then show how you got there.",
            "Only keep a line if a customer would care about it. Cut the rest.",
            "Use a real number, a real moment, or a real phrase. Drop anything you'd have to invent.",
            "Read the opening out loud. If your market would need a second read, rewrite it.",
        ],
        action_step: "Take your last post and highlight every line a customer would care about. If that's less than half, start the next post from those lines.",
    },
    PlaybookStep {
        index: 4,
        title: "The visibility rule",
        summary: "Followers miss far more of your posts than they see. Showing up once means they barely know you exist.",
        actions: &[
            "Post at least twice a day, every day, including the days you don't feel like it.",
            "Give each post its own angle on the same belief. Never the same wording twice.",
            "Once a week, write 14 openings (2 a day for 7 days) before the week starts.",
            "Keep one of the two daily posts short, so you still show up on a low-idea day.",
            "Block the two posting times in your calendar and treat them like appointments.",
            "Judge the whole week, not one post.",
        ],
        action_step: "Block two posting times for the next 7 days and write the 14 openings before Monday morning.",
    },
    PlaybookStep {
        index: 5,
        title: "The art of packaging",
        summary: "People don't skip your post because the idea is bad, they skip it because the first line gave them no reason to stop.",
        actions: &[
            "Write an opening that only works for this post. If it could belong to anyone, rewrite it.",
            "Put a result the reader can picture in the first line, not a vague topic.",
            "Read only the opening. If you wouldn't stop for it, write 3 new ones and pick the strongest.",
            "Keep one idea per post. If two points could stand alone, split them.",
            "Put the proof next to the claim in the same post: a real number or moment, not more explanation.",
            "Write in short lines and check it on your phone before you post.",
        ],
        action_step: "Take a post that already did well, write 3 new openings, and keep the one you'd stop for.",
    },
    PlaybookStep {
        index: 6,
        title: "The winner's playbook",
        summary: "Your followers missed it the first time, and the ones who saw it have already forgotten it.",
        actions: &[
            "Keep a list of posts that beat your usual views or got a lot of saves.",
            "If a post beats your usual views, rerun it within 2 weeks.",
            "Rerun it in a new format: a list, a screenshot, a short video, or an article.",
            "Quote-post the original when you rerun it, so new people can find the first version.",
            "Write a new opening and a new example, so people who saw the first one still get something new.",
            "When you sit down to write, open the winners list first, not a blank page.",
        ],
        action_step: "Pick one post from the last month that beat your usual views. Today, write a new version and a quote post of the original.",
    },
    PlaybookStep {
        index: 7,
        title: "Anatomy of a winning post",
        summary: "Views tell you people saw it. Saves tell you people wanted to use it later.",
        actions: &[
            "A usable list gets saved: \"44 Viral Twitter Hooks To Make People Stop Scrolling\" got 12,117 views and 387 bookmarks.",
            "One simple point with a name people knew got 21,472 views and 185 bookmarks.",
            "For every post, note views AND saves. Saves are the stronger signal.",
            "Ask: could the reader use this right away? If yes, it's a save candidate.",
            "Ask: does it make one clear point? If not, split or cut it.",
            "Pull your last 10 posts and rank them by saves, not likes.",
        ],
        action_step: "Pull up your last 10 posts. Write down the one with the most saves, then outline the rerun and the quote post today.",
    },
    PlaybookStep {
        index: 8,
        title: "The weekly content system",
        summary: "You don't stop posting because you run out of time, you stop because you sit down and don't know what to say.",
        actions: &[
            "Pick one belief for the week and make all 14 openings about it.",
            "Post at least twice a day from that list.",
            "Mix the formats through the week: a short post, a list, a screenshot, a story.",
            "Put one proof post in the week: a real result, moment, or number from your business.",
            "Each day, add a CTA under whichever post is doing best, never under a post nobody's reading.",
            "Share a lead magnet 1 to 3 times a week: a checklist, a discount, a free guide, or a waitlist.",
        ],
        action_step: "Outline the 14 posts, mark which 1 to 3 days get the lead magnet, and mark which post each day will carry the CTA.",
    },
    PlaybookStep {
        index: 9,
        title: "The 30-day blueprint",
        summary: "Posting pays off after people have seen you enough times to trust you. 30 days is long enough to start seeing it.",
        actions: &[
            "Week one: write the one-sentence belief, fix the bio, and start posting twice a day.",
            "Write from what you already have: a first sale, a mistake, a product lesson, something you figured out yourself.",
            "Week two: keep the same belief. Change the examples and openings. Start the winners list.",
            "Week three: rerun the winners in a new format and quote-post the originals.",
            "Keep posting twice a day even if one post takes off. The next posts make new people stay.",
            "Week four: check whether a regular reader could say what you stand for, and whether the right people are showing up.",
        ],
        action_step: "On day 30, finish: \"People who read me this month would say I am the person who ___.\" If you can't, keep going with the same belief next month.",
    },
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybookProgress {
    /// "step:action" keys, e.g. "1:0".
    #[serde(default)]
    pub done: BTreeSet<String>,
}

impl PlaybookProgress {
    pub fn key(step: u8, action: usize) -> String {
        format!("{step}:{action}")
    }

    pub fn is_done(&self, step: u8, action: usize) -> bool {
        self.done.contains(&Self::key(step, action))
    }

    pub fn toggle(&mut self, step: u8, action: usize) {
        let key = Self::key(step, action);
        if !self.done.remove(&key) {
            self.done.insert(key);
        }
    }

    pub fn step_done(&self, step: &PlaybookStep) -> usize {
        (0..step.actions.len())
            .filter(|index| self.is_done(step.index, *index))
            .count()
    }

    pub fn total_done(&self) -> usize {
        BRAND_PLAYBOOK.iter().map(|step| self.step_done(step)).sum()
    }

    pub fn total_actions() -> usize {
        BRAND_PLAYBOOK.iter().map(|step| step.actions.len()).sum()
    }

    pub fn percent(&self) -> u8 {
        let total = Self::total_actions();
        if total == 0 {
            return 0;
        }
        ((self.total_done() * 100) / total) as u8
    }
}

pub fn playbook_file(data_root: &Path) -> PathBuf {
    data_root.join(PLAYBOOK_FILE)
}

pub fn load_playbook(data_root: &Path) -> PlaybookProgress {
    std::fs::read_to_string(playbook_file(data_root))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_playbook(data_root: &Path, progress: &PlaybookProgress) -> Result<(), String> {
    std::fs::create_dir_all(data_root).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(progress).map_err(|error| error.to_string())?;
    std::fs::write(playbook_file(data_root), text).map_err(|error| error.to_string())
}

pub fn playbook_status_line(progress: &PlaybookProgress) -> String {
    format!(
        "{} of {} actions done · {}%",
        progress.total_done(),
        PlaybookProgress::total_actions(),
        progress.percent()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playbook_has_the_nine_ben_chan_steps() {
        assert_eq!(BRAND_PLAYBOOK.len(), 9);
        for (offset, step) in BRAND_PLAYBOOK.iter().enumerate() {
            assert_eq!(step.index as usize, offset + 1);
            assert!(!step.title.is_empty());
            assert!(!step.summary.is_empty());
            assert_eq!(step.actions.len(), 6, "step {} actions", step.index);
            assert!(!step.action_step.is_empty());
        }
        assert_eq!(PlaybookProgress::total_actions(), 54);
        assert_eq!(BRAND_PLAYBOOK[0].title, "Become the obvious choice");
        assert_eq!(BRAND_PLAYBOOK[8].title, "The 30-day blueprint");
    }

    #[test]
    fn progress_toggles_and_counts() {
        let mut progress = PlaybookProgress::default();
        assert_eq!(progress.percent(), 0);
        progress.toggle(1, 0);
        progress.toggle(1, 1);
        assert!(progress.is_done(1, 0));
        assert_eq!(progress.total_done(), 2);
        assert_eq!(progress.step_done(&BRAND_PLAYBOOK[0]), 2);
        progress.toggle(1, 0);
        assert!(!progress.is_done(1, 0));
        assert_eq!(progress.total_done(), 1);
        assert!(playbook_status_line(&progress).contains("1 of 54"));
    }

    #[test]
    fn progress_round_trips_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let mut progress = PlaybookProgress::default();
        progress.toggle(3, 4);
        progress.toggle(9, 5);
        save_playbook(dir.path(), &progress).unwrap();
        assert_eq!(load_playbook(dir.path()), progress);
        assert_eq!(load_playbook(&dir.path().join("missing")), PlaybookProgress::default());
    }
}
