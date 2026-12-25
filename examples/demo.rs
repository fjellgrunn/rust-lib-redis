use fjell_core::{Reader, Store};
use fjell_lib_redis::RedisStore;
use fjell_store_codec::StoreCodec;
use fjell_types::loads;
use redis::{Client, ConnectionAddr};
use serde_json::json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::open(std::env::var("FJELL_REDIS_URL")?)?;
    if !matches!(client.get_connection_info().addr(), ConnectionAddr::Tcp(host,_) if matches!(host.as_str(),"127.0.0.1"|"localhost"|"::1"))
    {
        return Err("Use an isolated local Redis server".into());
    }
    let scope = format!(
        "demo-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let codec = StoreCodec::new(
        &serde_json::from_str(include_str!("../fixtures/cup.json"))?,
        &scope,
    )?;
    let rows = codec.snapshot(&loads(include_str!("../fixtures/cup-items.json"))?)?;
    let row = rows
        .iter()
        .find(|r| r.key().kt() == "registration")
        .ok_or("missing registration")?;
    let revised = row.with_field("shirt", json!(17))?;
    let mut db = RedisStore::new(
        client.get_connection_with_timeout(Duration::from_secs(5))?,
        codec,
        Some(60_000),
    )?;
    db.create(row)?;
    db.replace(row, &revised)?;
    let saved = db.get(row.key())?.ok_or("missing after save")?;
    if saved != revised {
        return Err("roster mismatch".into());
    }
    println!(
        "{}",
        json!({"registration":saved.key().pk(),"shirt":saved.data()["shirt"]})
    );
    db.remove(&saved)?;
    Ok(())
}
