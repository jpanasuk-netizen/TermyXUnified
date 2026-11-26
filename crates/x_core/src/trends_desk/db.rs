//! SQLite database that tracks everything the desk knows across restarts:
//! posts seen, every take, the current take per card, reply drafts, replied
//! receipts, fetch runs, and cards archived on Refresh.
//!
//! `pack.json` still holds the older UI state; this is the durable store the
//! pink box and history read from.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, Connection};

use super::domain::SourcePost;
use super::pack::{ReplyMark, SavedTake};

fn open(root: &Path) -> rusqlite::Result<Connection> {
    let _ = std::fs::create_dir_all(root);
    let conn = Connection::open(root.join("desk.db"))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS takes (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            card_id     TEXT NOT NULL,
            text        TEXT NOT NULL,
            provider    TEXT NOT NULL DEFAULT '',
            tone        TEXT NOT NULL DEFAULT '',
            created_unix INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_takes_card ON takes(card_id);
        CREATE TABLE IF NOT EXISTS current_take (
            card_id     TEXT PRIMARY KEY,
            text        TEXT NOT NULL,
            provider    TEXT NOT NULL DEFAULT '',
            tone        TEXT NOT NULL DEFAULT '',
            updated_unix INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS replies (
            card_id     TEXT PRIMARY KEY,
            text        TEXT NOT NULL,
            status      TEXT NOT NULL DEFAULT '',
            receipt     TEXT NOT NULL DEFAULT '',
            updated_unix INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS posts (
            card_id     TEXT PRIMARY KEY,
            author      TEXT NOT NULL DEFAULT '',
            author_name TEXT NOT NULL DEFAULT '',
            text        TEXT NOT NULL DEFAULT '',
            url         TEXT NOT NULL DEFAULT '',
            likes       INTEGER NOT NULL DEFAULT 0,
            reposts     INTEGER NOT NULL DEFAULT 0,
            views       INTEGER NOT NULL DEFAULT 0,
            replies     INTEGER NOT NULL DEFAULT 0,
            created_at  TEXT NOT NULL DEFAULT '',
            first_seen_unix INTEGER NOT NULL DEFAULT 0,
            last_seen_unix  INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS runs (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            topic_id    TEXT NOT NULL,
            query       TEXT NOT NULL DEFAULT '',
            kind        TEXT NOT NULL DEFAULT '',
            post_count  INTEGER NOT NULL DEFAULT 0,
            fetched_unix INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS replied (
            card_id     TEXT PRIMARY KEY,
            url         TEXT NOT NULL DEFAULT '',
            status      TEXT NOT NULL DEFAULT '',
            text        TEXT NOT NULL DEFAULT '',
            at_unix     INTEGER NOT NULL DEFAULT 0,
            parent_id   TEXT NOT NULL DEFAULT '',
            parent_url  TEXT NOT NULL DEFAULT '',
            reply_id    TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS archived (
            card_id     TEXT PRIMARY KEY,
            topic_id    TEXT NOT NULL DEFAULT '',
            url         TEXT NOT NULL DEFAULT '',
            text        TEXT NOT NULL DEFAULT '',
            archived_unix INTEGER NOT NULL DEFAULT 0
        );",
    )?;
    Ok(conn)
}

pub fn save_take(root: &Path, card_id: &str, take: &SavedTake, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO takes(card_id, text, provider, tone, created_unix) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![card_id, take.text, take.provider, take.tone, now],
        );
    }
}

pub fn save_current(root: &Path, card_id: &str, take: &SavedTake, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO current_take(card_id, text, provider, tone, updated_unix) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(card_id) DO UPDATE SET
                text = excluded.text, provider = excluded.provider,
                tone = excluded.tone, updated_unix = excluded.updated_unix",
            params![card_id, take.text, take.provider, take.tone, now],
        );
    }
}

pub fn save_reply(root: &Path, card_id: &str, text: &str, status: &str, receipt: &str, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO replies(card_id, text, status, receipt, updated_unix) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(card_id) DO UPDATE SET
                text = excluded.text, status = excluded.status,
                receipt = excluded.receipt, updated_unix = excluded.updated_unix",
            params![card_id, text, status, receipt, now],
        );
    }
}

/// Upsert every post a fresh run returned (keeps first-seen, updates last-seen).
pub fn save_posts(root: &Path, posts: &[SourcePost], now: i64) {
    let Ok(conn) = open(root) else {
        return;
    };
    for post in posts {
        let _ = conn.execute(
            "INSERT INTO posts(card_id, author, author_name, text, url, likes, reposts, views, replies, created_at, first_seen_unix, last_seen_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
             ON CONFLICT(card_id) DO UPDATE SET
                author = excluded.author, author_name = excluded.author_name,
                text = excluded.text, url = excluded.url, likes = excluded.likes,
                reposts = excluded.reposts, views = excluded.views,
                replies = excluded.replies, created_at = excluded.created_at,
                last_seen_unix = excluded.last_seen_unix",
            params![
                post.id,
                post.author,
                post.author_name,
                post.text,
                post.url,
                post.likes as i64,
                post.reposts as i64,
                post.views as i64,
                post.replies as i64,
                post.created_at.clone().unwrap_or_default(),
                now
            ],
        );
    }
}

pub fn save_run(root: &Path, topic_id: &str, query: &str, kind: &str, post_count: usize, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO runs(topic_id, query, kind, post_count, fetched_unix) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![topic_id, query, kind, post_count as i64, now],
        );
    }
}

/// Sync every replied receipt (the "already replied to" record) into the DB.
pub fn sync_replied(root: &Path, marks: &[ReplyMark]) {
    let Ok(conn) = open(root) else {
        return;
    };
    for mark in marks {
        let _ = conn.execute(
            "INSERT INTO replied(card_id, url, status, text, at_unix, parent_id, parent_url, reply_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(card_id) DO UPDATE SET
                url = excluded.url, status = excluded.status, text = excluded.text,
                at_unix = excluded.at_unix, parent_id = excluded.parent_id,
                parent_url = excluded.parent_url, reply_id = excluded.reply_id",
            params![
                mark.card_id,
                mark.url,
                mark.status,
                mark.text,
                mark.at_unix,
                mark.parent_id,
                mark.parent_url,
                mark.reply_id
            ],
        );
    }
}

pub fn save_archived(root: &Path, topic_id: &str, post: &SourcePost, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO archived(card_id, topic_id, url, text, archived_unix) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(card_id) DO UPDATE SET
                topic_id = excluded.topic_id, url = excluded.url,
                text = excluded.text, archived_unix = excluded.archived_unix",
            params![post.id, topic_id, post.url, post.text, now],
        );
    }
}

pub fn load_current(root: &Path) -> HashMap<String, SavedTake> {
    let mut out = HashMap::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare("SELECT card_id, text, provider, tone FROM current_take") else {
        return out;
    };
    let Ok(rows) = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            SavedTake {
                text: row.get(1)?,
                provider: row.get(2)?,
                tone: row.get(3)?,
            },
        ))
    }) else {
        return out;
    };
    for row in rows.flatten() {
        out.insert(row.0, row.1);
    }
    out
}
