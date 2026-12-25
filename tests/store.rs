use fjell_core::{Reader, Store, copy_verified};
use fjell_lib_redis::RedisStore;
use fjell_store_codec::StoreCodec;
use fjell_types::{Error, Item, loads};
use redis::{Client, Connection, ConnectionAddr, cmd};
use serde_json::json;
use std::sync::{Arc, Barrier};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn client() -> Client {
    let client =
        Client::open(std::env::var("FJELL_REDIS_URL").expect("local FJELL_REDIS_URL required"))
            .unwrap();
    assert!(
        matches!(client.get_connection_info().addr(),ConnectionAddr::Tcp(h,_) if matches!(h.as_str(),"127.0.0.1"|"localhost"|"::1"))
    );
    client
}
fn scope() -> String {
    format!(
        "t-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}
fn conn() -> Connection {
    client()
        .get_connection_with_timeout(Duration::from_secs(5))
        .unwrap()
}
fn rows() -> Vec<Item> {
    loads(include_str!("../fixtures/ledger-items.json")).unwrap()
}
fn codec(s: &str) -> StoreCodec {
    StoreCodec::new(
        &serde_json::from_str(include_str!("../fixtures/ledger.json")).unwrap(),
        s,
    )
    .unwrap()
}
fn store(s: &str) -> RedisStore<Connection> {
    RedisStore::new(conn(), codec(s), Some(60_000)).unwrap()
}

#[test]
fn store_contract() {
    let s = scope();
    let mut a = store(&s);
    let mut b = store(&s.to_uppercase());
    let rows = rows();
    let entry = &rows[2];
    let k = entry.key();
    let next = entry.with_field("category", json!("adjustment")).unwrap();
    assert_eq!(a.get(k).unwrap(), None);
    for row in &rows {
        a.create(row).unwrap();
        assert_eq!(a.get(row.key()).unwrap().as_ref(), Some(row));
        assert_eq!(b.get(row.key()).unwrap(), None);
    }
    assert!(matches!(a.create(&next), Err(Error::Duplicate)));
    assert!(copy_verified(&mut a, &mut b, k).unwrap());
    assert!(!copy_verified(&mut a, &mut b, k).unwrap());
    assert!(matches!(a.replace(entry, &rows[3]), Err(Error::Invalid(_))));
    assert!(
        a.replace(entry, &entry.with_field("extra", json!(true)).unwrap())
            .is_err()
    );
    assert_eq!(a.get(k).unwrap().as_ref(), Some(entry));
    a.replace(entry, &next).unwrap();
    assert!(matches!(a.remove(entry), Err(Error::Conflict)));
    assert!(matches!(a.replace(entry, &next), Err(Error::Conflict)));
    assert_eq!(a.get(k).unwrap().as_ref(), Some(&next));
    assert_eq!(b.get(k).unwrap().as_ref(), Some(entry));
    a.remove(&next).unwrap();
    assert_eq!(a.get(k).unwrap(), None);
    assert!(matches!(a.replace(&next, entry), Err(Error::Conflict)));
    assert!(matches!(a.remove(entry), Err(Error::Conflict)));
}

#[test]
fn concurrent_create_and_compare() {
    let s = scope();
    let mut previous: Option<Item> = None;
    for phase in 0..2 {
        let barrier = Arc::new(Barrier::new(6));
        let workers: Vec<_> = (0..6)
            .map(|i| {
                let (s, b, p) = (s.clone(), barrier.clone(), previous.clone());
                std::thread::spawn(move || {
                    b.wait();
                    let mut db = store(&s);
                    let next = rows()[2]
                        .with_field("category", json!(format!("{phase}-{i}")))
                        .unwrap();
                    let result = match &p {
                        None => db.create(&next),
                        Some(prev) => db.replace(prev, &next),
                    };
                    match result {
                        Ok(()) => Some(next),
                        Err(Error::Duplicate) if phase == 0 => None,
                        Err(Error::Conflict) if phase == 1 => None,
                        _ => panic!("unexpected write result"),
                    }
                })
            })
            .collect();
        let winners: Vec<_> = workers
            .into_iter()
            .filter_map(|w| w.join().unwrap())
            .collect();
        assert_eq!(winners.len(), 1);
        previous = store(&s).get(rows()[2].key()).unwrap();
        assert_eq!(previous.as_ref(), winners.first());
    }
}

#[test]
fn expiry_and_permanent_records() {
    let s = scope();
    for ttl in [0, 2147483648] {
        assert!(RedisStore::new(conn(), codec(&s), Some(ttl)).is_err());
    }
    let row = &rows()[2];
    let key = codec(&s).address(row.key()).unwrap();
    let mut raw = conn();
    let mut db = store(&s);
    db.create(row).unwrap();
    let ttl = cmd("PTTL").arg(&key).query::<i64>(&mut raw).unwrap();
    assert!((1..=60000).contains(&ttl));
    cmd("PEXPIRE")
        .arg(&key)
        .arg(30000)
        .query::<()>(&mut raw)
        .unwrap();
    let next = row.with_field("category", json!("maps")).unwrap();
    db.replace(row, &next).unwrap();
    let ttl = cmd("PTTL").arg(&key).query::<i64>(&mut raw).unwrap();
    assert!((1..=30000).contains(&ttl));
    cmd("PEXPIRE")
        .arg(&key)
        .arg(0)
        .query::<()>(&mut raw)
        .unwrap();
    assert_eq!(db.get(row.key()).unwrap(), None);
    assert!(matches!(db.replace(&next, row), Err(Error::Conflict)));
    let mut permanent = RedisStore::new(db.into_inner(), codec(&s), None).unwrap();
    permanent.create(row).unwrap();
    let ttl = cmd("PTTL").arg(&key).query::<i64>(&mut raw).unwrap();
    permanent.remove(row).unwrap();
    assert_eq!(ttl, -1);
}
#[test]
fn malformed_and_misrouted() {
    let s = scope();
    let c = codec(&s);
    let entry = &rows()[2];
    let addr = c.address(entry.key()).unwrap();
    let mut raw = conn();
    let mut a = store(&s);
    for value in [
        codec(&s.to_uppercase())
            .pack(entry)
            .unwrap()
            .body
            .into_bytes(),
        c.pack(&rows()[3]).unwrap().body.into_bytes(),
        vec![255],
        vec![],
        b"{}".to_vec(),
    ] {
        cmd("SET")
            .arg(&addr)
            .arg(&value)
            .arg("EX")
            .arg(60)
            .query::<()>(&mut raw)
            .unwrap();
        assert!(a.get(entry.key()).is_err());
        assert!(matches!(a.remove(entry), Err(Error::Conflict)));
        assert!(matches!(a.create(entry), Err(Error::Duplicate)));
        assert_eq!(
            cmd("GET").arg(&addr).query::<Vec<u8>>(&mut raw).unwrap(),
            value
        );
    }
}
