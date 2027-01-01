use orin_household::{apply, open, Proposal, Result};
use std::io::{self, Read};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if !(5..=6).contains(&args.len()) {
        return Err("usage: orin-household DATABASE SCOPE REQUEST REVISION [APPROVAL_FILE]".into());
    }
    let mut input = String::new();
    io::stdin().take(4097).read_to_string(&mut input)?;
    if input.len() > 4096 {
        return Err("proposal too large".into());
    }
    let proposal: Proposal = serde_json::from_str(&input)?;
    let approval = args.get(5).map(std::fs::read_to_string).transpose()?;
    let approved = approval.as_deref().map(serde_json::from_str).transpose()?;
    let mut db = open(&args[1])?;
    let result = apply(
        &mut db, &args[2], &args[3], args[4].parse()?, &proposal, approved.as_ref(),
    )?;
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
