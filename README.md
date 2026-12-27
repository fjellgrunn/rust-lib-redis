# fjell-lib-redis · Rust

Perform scoped key lookups, create once and conditionally replace or remove an Item in Redis. A successful replacement preserves the remaining expiry.

[Source release 0.1.0](https://github.com/fjellgrunn/rust-lib-redis/tree/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Replace one value

Read a complete Item and use it as the expected value in a conditional replacement. If the value changed or expired, re-read before retrying. Test that an update preserves the remaining lifetime of an expiring key.

**Public API** · `RedisStore`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-lib-redis = { git = "https://github.com/fjellgrunn/rust-lib-redis", rev = "3b10ca18e5c45938c74a86af96ea6a2355d3b3d4" }
```

[API reference](https://getfjell.com/lib-redis.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-lib-redis) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-lib-redis)

## Run the example

This is a v0.1.0 source project. Start in a clean checkout with Rust 1.89+ with Cargo.
Run an isolated local Redis instance with scripting and `KEEPTTL` support. CI uses Redis 8 on a dynamically assigned port. The commands below assume a disposable server on port 6379. Tests use private synthetic scopes and never flush the database.

```sh
export FJELL_REDIS_URL=redis://127.0.0.1:6379
cargo run --locked --example demo
```

The conditional update changes one field on record 0 to 17. The read returns 17. The conditional removal deletes only that matching value.

<details>
<summary>Sample application · fixture values and source</summary>

The example updates registration zero to shirt 17, reads it back and removes only its own matching record.

```rust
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
```

</details>

## When to use it

Use RedisStore for a direct read, create-if-absent, compare-and-replace or compare-and-remove of one full Item. Each command uses one key and preserves the complete parent coordinate. Writes compare the original canonical body including its events and references.

For listing children, use MongoDB or SQL. For an immutable historical report, use a snapshot store. A cache with eviction or expiry cannot establish that a customer record has ceased to exist.

## Single-key behavior

| Call | Redis operation | Result |
| --- | --- | --- |
| `get` | `GET` and a strict UTF-8 and address check | Complete Item or absence. Invalid bytes fail. |
| `create` | `SET … NX` with optional `PX` | Duplicate on an occupied address. No replacement. |
| `replace` | Lua compares the original bytes, then `SET … KEEPTTL` | Conflict if missing, expired or different. Never moves a key. |
| `remove` | Lua compares the original bytes, then `DEL` | Conditional hard delete of this key only. |

The [codec](https://github.com/fjellgrunn/rust-store-codec) scopes every address. Set a TTL of 1–2,147,483,647 milliseconds on creation or omit it for no expiry. A read or replacement leaves the expiry deadline alone. A value changed away and back to the exact original bytes compares equal. Add a monotone domain revision if that matters to the business.

Use a direct connection to the Redis primary, without client-side caching or key prefix rewriting. The application owns credentials, connection lifecycle, timeout, retry settings and access policy. Authorize before deriving a scope, use the driver's ordinary UTF-8 byte representation, restrict access to the intended keys and protect connections outside the loopback lab. A returned error after a lost response can have an unknown write outcome. Never assume a cross-key transaction, durability, parent existence, or atomicity across databases. The store neither scans keys nor performs automatic retries.

## Verify a change

```sh
export FJELL_REDIS_URL=redis://127.0.0.1:6379
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo && cargo package --locked --list
```

Use the pinned revisions in this repository. See the [playbooks](docs/playbooks.md)
for failure cases and the [Apache 2.0 license](LICENSE) for terms.
