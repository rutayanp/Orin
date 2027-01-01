//! Trusted caller supplies scope, request ID, expected revision and approval.
//! Never derive those fields from the model's response.
pub mod reminders;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum List {
    Shopping,
    Todo,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Add,
    Complete,
    List,
    Clarify,
    #[serde(rename = "complete_except")]
    CompleteExcept,
    Undo,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub op: Op,
    pub list: List,
    pub item: String,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Snapshot {
    pub revision: i64,
    pub items: Vec<String>,
}

pub fn open(path: &str) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(3))?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS items (
           scope TEXT, category TEXT, label TEXT COLLATE NOCASE,
           PRIMARY KEY(scope,category,label));
         CREATE TABLE IF NOT EXISTS events (
           scope TEXT, request TEXT, category TEXT, revision INTEGER,
           action TEXT NOT NULL, result TEXT NOT NULL,
           created_utc TEXT DEFAULT CURRENT_TIMESTAMP,
           PRIMARY KEY(scope,request), UNIQUE(scope,category,revision));",
    )?;
    reminders::init(&db)?;
    Ok(db)
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}

pub fn apply(
    db: &mut Connection,
    scope: &str,
    request: &str,
    expected: i64,
    proposal: &Proposal,
    approved: Option<&Proposal>,
) -> Result<Snapshot> {
    if !identifier(scope) || !identifier(request) || expected < 0 {
        return Err("invalid caller metadata".into());
    }
    let label = &proposal.item;
    match proposal.op {
        Op::Clarify => return Err("clarification required".into()),
        Op::List if !label.is_empty() => return Err("unexpected item".into()),
        Op::List => {}
        _ => {
            if approved != Some(proposal) {
                return Err("exact approval required".into());
            }
            if label.trim() != label || label.is_empty() || label.len() > 80
                || label.chars().any(char::is_control)
            {
                return Err("invalid item".into());
            }
        }
    }

    let category = match proposal.list {
        List::Shopping => "shopping",
        List::Todo => "todo",
    };
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let action = serde_json::to_string(&(expected, proposal))?;
    let mut revision: i64 = tx.query_row(
        "SELECT coalesce(max(revision),0) FROM events WHERE scope=? AND category=?",
        [scope, category],
        |row| row.get(0),
    )?;
    if proposal.op != Op::List {
        let prior: Option<(String, String)> = tx.query_row(
            "SELECT action,result FROM events WHERE scope=? AND request=?",
            [scope, request],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        if let Some((original, result)) = prior {
            if original != action {
                return Err("request ID reused".into());
            }
            return Ok(serde_json::from_str(&result)?);
        }
        if revision != expected {
            return Err("stale revision".into());
        }
        match proposal.op {
            Op::Undo => {
                let target: String = tx.query_row(
                    "SELECT request FROM events WHERE scope=? AND category=? AND revision=?",
                    params![scope, category, revision], |row| row.get(0),
                )?;
                if target != *label {
                    return Err("undo target is not current".into());
                }
                let previous = if revision == 1 {
                    Vec::new()
                } else {
                    let json: String = tx.query_row(
                        "SELECT result FROM events WHERE scope=? AND category=? AND revision=?",
                        params![scope, category, revision - 1], |row| row.get(0),
                    )?;
                    serde_json::from_str::<Snapshot>(&json)?.items
                };
                tx.execute("DELETE FROM items WHERE scope=? AND category=?", [scope, category])?;
                for item in previous {
                    tx.execute("INSERT INTO items(scope,category,label) VALUES(?,?,?)",
                        params![scope, category, item])?;
                }
            }
            Op::CompleteExcept => {
                let exists: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM items WHERE scope=? AND category=? AND label=?)",
                    params![scope, category, label], |row| row.get(0),
                )?;
                if !exists || tx.execute(
                    "DELETE FROM items WHERE scope=? AND category=? AND label<>?",
                    params![scope, category, label],
                )? == 0 {
                    return Err("missing exception or nothing to complete".into());
                }
            }
            Op::Add | Op::Complete => {
                let sql = if proposal.op == Op::Add {
                    "INSERT INTO items(scope,category,label) VALUES(?,?,?)"
                } else {
                    "DELETE FROM items WHERE scope=? AND category=? AND label=?"
                };
                if tx.execute(sql, params![scope, category, label])? != 1 {
                    return Err("item not found".into());
                }
            }
            _ => return Err("invalid operation".into()),
        }
        revision = revision.checked_add(1).ok_or("revision exhausted")?;
    }
    let mut stmt = tx.prepare(
        "SELECT label FROM items WHERE scope=? AND category=? ORDER BY label",
    )?;
    let items = stmt.query_map([scope, category], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    drop(stmt);
    let result = Snapshot { revision, items };
    if proposal.op != Op::List {
        tx.execute(
            "INSERT INTO events(scope,request,category,revision,action,result) VALUES(?,?,?,?,?,?)",
            params![scope, request, category, revision, action, serde_json::to_string(&result)?],
        )?;
    }
    tx.commit()?;
    Ok(result)
}
