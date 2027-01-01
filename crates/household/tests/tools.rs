use orin_household::{apply, open, List, Op, Proposal};
use std::sync::{Arc, Barrier};
use std::thread;

fn add(item: &str) -> Proposal {
    Proposal { op: Op::Add, list: List::Shopping, item: item.into() }
}

#[test]
fn approvals_replays_and_scope() {
    let mut db = open(":memory:").unwrap();
    let milk = add("milk");
    let eggs = add("eggs");
    let read = Proposal { op: Op::List, ..add("") };
    assert!(apply(&mut db, "home", "a", 0, &milk, None).is_err());
    assert!(apply(&mut db, "home", "a", 0, &milk, Some(&eggs)).is_err());
    let first = apply(&mut db, "home", "a", 0, &milk, Some(&milk)).unwrap();
    assert_eq!(first.items, ["milk"]);
    assert!(apply(&mut db, "home", "a", 1, &eggs, Some(&eggs)).is_err());
    assert!(apply(&mut db, "home", "b", 0, &eggs, Some(&eggs)).is_err());
    assert!(apply(&mut db, "home", "b", 1, &milk, Some(&milk)).is_err());
    assert!(apply(&mut db, "other", "c", 0, &read, None).unwrap().items.is_empty());
    let done = Proposal { op: Op::Complete, ..add("milk") };
    let last = apply(&mut db, "home", "d", 1, &done, Some(&done)).unwrap();
    assert!(last.items.is_empty());
    assert_eq!(last.revision, 2);
    assert_eq!(apply(&mut db, "home", "a", 0, &milk, Some(&milk)).unwrap(), first);
    assert_eq!(apply(&mut db, "home", "e", 0, &read, None).unwrap(), last);
}

#[test]
fn reject_untrusted_metadata_and_invalid_items() {
    for input in [
        r#"{"op":"add","list":"todo","item":"x","scope":"admin"}"#,
        r#"{"op":"shell","list":"todo","item":"x"}"#,
        r#"{"op":"list","list":"private","item":""}"#,
    ] {
        assert!(serde_json::from_str::<Proposal>(input).is_err());
    }
    let mut db = open(":memory:").unwrap();
    for name in ["", " milk", "x\ny", &"a".repeat(81)] {
        let p = add(name);
        assert!(apply(&mut db, "home", "a", 0, &p, Some(&p)).is_err());
    }
}

#[test]
fn only_one_writer_commits_from_a_shared_snapshot() {
    let path = std::env::temp_dir().join(format!("orin-test-{}.db", std::process::id()));
    let path = path.to_str().unwrap();
    let mut db = open(path).unwrap();
    let gate = Arc::new(Barrier::new(2));
    let handles: Vec<_> = ["milk", "eggs"].into_iter().map(|item| {
        let mut conn = open(path).unwrap();
        let ready = gate.clone();
        thread::spawn(move || {
            let p = add(item);
            ready.wait();
            apply(&mut conn, "home", item, 0, &p, Some(&p)).is_ok()
        })
    }).collect();
    let successes = handles.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    assert_eq!(successes, 1);
    let read = Proposal { op: Op::List, ..add("") };
    let result = apply(&mut db, "home", "read", 0, &read, None).unwrap();
    assert_eq!(result.revision, 1);
    assert_eq!(result.items.len(), 1);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn contextual_completion_and_compensating_undo() {
    let mut db = open(":memory:").unwrap();
    for (revision, name) in ["milk", "bread", "eggs"].into_iter().enumerate() {
        let p = add(name);
        apply(&mut db, "home", name, revision as i64, &p, Some(&p)).unwrap();
    }
    let bulk = Proposal { op: Op::CompleteExcept, ..add("Bread") };
    let missing = Proposal { op: Op::CompleteExcept, ..add("pear") };
    assert!(apply(&mut db, "home", "bulk", 3, &missing, Some(&missing)).is_err());
    assert!(apply(&mut db, "home", "bulk", 2, &bulk, Some(&bulk)).is_err());
    assert!(apply(&mut db, "home", "bulk", 3, &bulk, None).is_err());
    let result = apply(&mut db, "home", "bulk", 3, &bulk, Some(&bulk)).unwrap();
    assert_eq!(result.items, ["bread"]);
    let old = Proposal { op: Op::Undo, ..add("eggs") };
    assert!(apply(&mut db, "home", "back", 4, &old, Some(&old)).is_err());
    let undo = Proposal { op: Op::Undo, ..add("bulk") };
    let restored = apply(&mut db, "home", "back", 4, &undo, Some(&undo)).unwrap();
    assert_eq!(restored.revision, 5);
    assert_eq!(restored.items, ["bread", "eggs", "milk"]);
    assert_eq!(apply(&mut db, "home", "back", 4, &undo, Some(&undo)).unwrap(), restored);
    assert!(apply(&mut db, "home", "again", 4, &undo, Some(&undo)).is_err());
}
