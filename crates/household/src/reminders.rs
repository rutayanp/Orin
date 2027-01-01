//! SQLite-backed one-shot reminders. The caller authenticates scope and
//! supplies UTC Unix seconds. No model, network or notification dependency.
use super::{identifier, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Reminder {
    pub id: String,
    pub due: i64,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Delivery {
    pub reminder: Reminder,
    pub attempt: i64,
}

pub(crate) fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS reminders (
            scope TEXT NOT NULL, id TEXT NOT NULL, due INTEGER NOT NULL,
            message TEXT NOT NULL, lease_until INTEGER NOT NULL DEFAULT 0,
            attempt INTEGER NOT NULL DEFAULT 0, delivered INTEGER,
            PRIMARY KEY(scope,id));
         CREATE INDEX IF NOT EXISTS pending_due ON reminders(scope,due,id)
            WHERE delivered IS NULL;",
    )?;
    Ok(())
}

pub fn schedule(db: &mut Connection, scope: &str, job: &Reminder, approved: &Reminder) -> Result<()> {
    if job != approved || !identifier(scope) || !identifier(&job.id) || job.due < 0
        || job.message.trim().is_empty() || job.message.len() > 512
        || job.message.chars().any(char::is_control)
    {
        return Err("invalid or unapproved reminder".into());
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let inserted = tx.execute(
        "INSERT INTO reminders(scope,id,due,message) VALUES(?,?,?,?)
         ON CONFLICT(scope,id) DO NOTHING",
        params![scope, job.id, job.due, job.message],
    )?;
    if inserted == 0 {
        let same: bool = tx.query_row(
            "SELECT due=? AND message=? FROM reminders WHERE scope=? AND id=?",
            params![job.due, job.message, scope, job.id], |row| row.get(0),
        )?;
        if !same {
            return Err("reminder ID reused".into());
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn claim(db: &mut Connection, scope: &str, now: i64) -> Result<Option<Delivery>> {
    if !identifier(scope) || now < 0 {
        return Err("invalid worker context".into());
    }
    let until = now.checked_add(30).ok_or("invalid lease")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let delivery = tx.query_row(
        "UPDATE reminders SET lease_until=?1, attempt=attempt+1
         WHERE scope=?2 AND id=(
           SELECT id FROM reminders WHERE scope=?2 AND due<=?3
             AND delivered IS NULL AND lease_until<=?3 ORDER BY due,id LIMIT 1)
         RETURNING id,due,message,attempt",
        params![until, scope, now],
        |row| Ok(Delivery {
            reminder: Reminder { id: row.get(0)?, due: row.get(1)?, message: row.get(2)? },
            attempt: row.get(3)?,
        }),
    ).optional()?;
    tx.commit()?;
    Ok(delivery)
}

pub fn acknowledge(db: &Connection, scope: &str, id: &str, attempt: i64, now: i64) -> Result<()> {
    if !identifier(scope) || !identifier(id) || attempt < 1 || now < 0 {
        return Err("invalid receipt".into());
    }
    let rows = db.execute(
        "UPDATE reminders SET delivered=?1 WHERE scope=?2 AND id=?3 AND attempt=?4
         AND delivered IS NULL AND lease_until>?1 AND lease_until-30<=?1",
        params![now, scope, id, attempt],
    )?;
    if rows != 1 {
        return Err("stale or unknown delivery".into());
    }
    Ok(())
}
