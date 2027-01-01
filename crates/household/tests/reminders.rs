use orin_household::open;
use orin_household::reminders::{acknowledge, claim, schedule, Reminder};

fn reminder(id: &str, due: i64) -> Reminder {
    Reminder { id: id.into(), due, message: "test".into() }
}

#[test]
fn deadline_recovery_and_replay() {
    let mut db = open(":memory:").unwrap();
    let job = reminder("timer", 100);
    let changed = reminder("timer", 200);
    assert!(schedule(&mut db, "home", &job, &changed).is_err());
    assert!(claim(&mut db, "home", 100).unwrap().is_none());
    schedule(&mut db, "home", &job, &job).unwrap();
    assert!(schedule(&mut db, "home", &changed, &changed).is_err());
    assert!(claim(&mut db, "home", 99).unwrap().is_none());
    assert!(claim(&mut db, "other", 100).unwrap().is_none());
    let first = claim(&mut db, "home", 100).unwrap().unwrap();
    assert_eq!(first.attempt, 1);
    assert!(claim(&mut db, "home", 129).unwrap().is_none());
    assert!(acknowledge(&db, "home", "timer", 1, 130).is_err());
    let second = claim(&mut db, "home", 130).unwrap().unwrap();
    assert_eq!(second.attempt, 2);
    assert!(acknowledge(&db, "home", "timer", 1, 131).is_err());
    assert!(acknowledge(&db, "other", "timer", 2, 131).is_err());
    acknowledge(&db, "home", "timer", 2, 131).unwrap();
    schedule(&mut db, "home", &job, &job).unwrap();
    assert!(claim(&mut db, "home", 200).unwrap().is_none());
}

#[test]
fn workers_serialize_across_restarts() {
    let path = std::env::temp_dir().join(format!("orin-queue-{}.db", std::process::id()));
    let path = path.to_str().unwrap();
    let mut db = open(path).unwrap();
    let job = reminder("test", 7);
    schedule(&mut db, "home", &job, &job).unwrap();
    drop(db);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let workers: Vec<_> = (0..2).map(|_| {
        let mut conn = open(path).unwrap();
        let barrier = barrier.clone();
        std::thread::spawn(move || {
            barrier.wait();
            claim(&mut conn, "home", 7).unwrap()
        })
    }).collect();
    let results: Vec<_> = workers.into_iter().filter_map(|w| w.join().unwrap()).collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].reminder, job);
    let mut db = open(path).unwrap();
    assert_eq!(claim(&mut db, "home", 37).unwrap().unwrap().attempt, 2);
    drop(db);
    std::fs::remove_file(path).unwrap();
}
