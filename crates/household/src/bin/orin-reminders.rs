use orin_household::reminders::{acknowledge, claim, schedule, Reminder};
use orin_household::{open, Result};
use std::io::{self, Read};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path, scope, command, rest @ ..] = args.as_slice() else {
        return Err("expected DATABASE SCOPE COMMAND".into());
    };
    let mut db = open(path)?;
    let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())?;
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
        ("claim", []) => println!("{}", serde_json::to_string(&claim(&mut db, scope, now)?)?),
        ("ack", [id, token]) => acknowledge(&db, scope, id, token.parse()?, now)?,
        _ => return Err("expected schedule APPROVAL_FILE, claim or ack ID ATTEMPT".into()),
    }
    Ok(())
}
