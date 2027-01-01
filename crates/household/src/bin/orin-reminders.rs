use orin_household::reminders::{acknowledge, claim, schedule, Reminder};
use orin_household::{open, Result};
use std::io::{self, Read};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::io::Write;

fn unix_time() -> Result<i64> {
    Ok(i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())?)
}

// Emit a single JSON line per claim. Only a trusted consumer can acknowledge
// successful delivery, using the separate ack command. A failed pipe leaves
// the lease recoverable and never silently marks the reminder delivered.
fn watch(db: &mut rusqlite::Connection, scope: &str) -> Result<()> {
    let mut out = io::stdout().lock();
    loop {
        match claim(db, scope, unix_time()?)? {
            Some(delivery) => {
                serde_json::to_writer(&mut out, &delivery)?;
                writeln!(out)?;
                out.flush()?;
            }
            None => std::thread::sleep(Duration::from_millis(250)),
        }
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path, scope, command, rest @ ..] = args.as_slice() else {
        return Err("expected DATABASE SCOPE COMMAND".into());
    };
    let mut db = open(path)?;
    let now = unix_time()?;
    match (command.as_str(), rest) {
        ("schedule", [approval]) => {
            let mut bytes = Vec::new();
            io::stdin().take(4097).read_to_end(&mut bytes)?;
            if bytes.len() > 4096 {
                return Err("input too large".into());
            }
            let job: Reminder = serde_json::from_slice(&bytes)?;
            let allowed = serde_json::from_slice(&std::fs::read(approval)?)?;
            schedule(&mut db, scope, &job, &allowed)?;
        }
        ("watch", []) => watch(&mut db, scope)?,
        ("claim", []) => println!("{}", serde_json::to_string(&claim(&mut db, scope, now)?)?),
        ("ack", [id, token]) => acknowledge(&db, scope, id, token.parse()?, now)?,
        _ => return Err("expected schedule APPROVAL_FILE, claim, watch or ack ID ATTEMPT".into()),
    }
    Ok(())
}
