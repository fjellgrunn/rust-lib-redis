# Using fjell-lib-redis 0.1.0 with an agent

A shared, expiring copy needs atomic changes at one key and a clear rule for what happens to its lifetime.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `RedisStore`. Use a checked source revision and its lockfile. A version label alone does not establish registry availability.

Supply a connection, a compatible StoreCodec and an explicit expiry policy. Re-read with an independent connection. Validate the lifetime on the server after a conditional replacement.

**Skip it when appropriate.** A single-process lookup with no shared expiry can use an in-memory cache. Child searches need a store that supports them.

**First test.** Race two creates or replay a stale remove. Check one winner and no unintended deletion. Expire the copy and verify that the authority still holds the Item.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Working on rust-lib-redis

Does the caller know the complete key and need a conditional edit? A roster screen can cache registration zero for one team season and change a shirt only if the cached record still matches the one it showed. One Redis command decides each outcome.

## Decide before coding

Use RedisStore for a direct read, create-if-absent, compare-and-replace or compare-and-remove of one full Item. Each command uses one key and preserves the complete parent coordinate. Writes compare the original canonical body including its events and references.

For listing children, use MongoDB or SQL. For an immutable historical report, use a snapshot store. A cache with eviction or expiry cannot establish that a customer record has ceased to exist.

1. Identify the authorized scope, kind, ID type, complete nearest-parent-first path and required operations. A role or label from a URL is insufficient to authorize a read.
2. Read [the runnable example](examples/demo.rs) and [playbooks](docs/playbooks.md). Reproduce the smallest relevant case with synthetic data.
3. Add the missing test first. Keep versioned fixtures and existing consumers working. A change to stored bytes needs a new format, a compatibility reader and a reviewed migration.
4. Test the public interface and an error path. Do not turn a missing feature into a quiet fallback. Leave real user records, production environments and release tags alone.
5. Report the revision, runtime, commands, failures, evidence and limits. Keep credentials, full records and physical keys out of logs.

## Verify here

Use Rust 1.89+ with Cargo. Run an isolated local Redis instance with scripting and `KEEPTTL` support. CI uses Redis 8 on a dynamically assigned port. The commands below assume a disposable server on port 6379. Tests use private synthetic scopes and never flush the database.

```sh
export FJELL_REDIS_URL=redis://127.0.0.1:6379
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo && cargo package --locked --list
```

The example updates registration zero to shirt 17, reads it back and removes only its own matching record.

The Lua script needs GET, SET, DEL and EVAL. Document the server, persistence and eviction settings separately. The suite uses standalone loopback Redis and does not exercise failover or cluster routing.
