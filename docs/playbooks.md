# Redis playbooks · Rust

## Choose the boundary

Does the caller know the complete key and need a conditional edit? A roster screen can cache registration zero for one team season and change a shirt only if the cached record still matches the one it showed. One Redis command decides each outcome.

For listing children, use MongoDB or SQL. For an immutable historical report, use a snapshot store. A cache with eviction or expiry cannot establish that a customer record has ceased to exist.

## A delayed shirt edit

1. Authenticate the operator and obtain permission for the registration's team and season. Build a codec from a trusted scope. Fetch the full registration. A projection with just a shirt and position cannot stand in for it.
2. Derive a revision with the same identity. Apply approved fields and application event timestamps. Request `replace(old, revised)`.
3. On conflict, re-read. Absence might mean expiry. Check the source of truth before deciding to create another cached copy. If the value changed, show the new revision and ask for a fresh edit.
4. On timeout, compare an authoritative read with the expected result and your operation identifier. Equality alone cannot attribute the write to this request. Preserve uncertainty and reconcile. Never reset the TTL to hide a conflict.
5. When copying across stores, commit the authoritative write first, invalidate any cached predecessor conditionally, and record reconciliation work if the cache is unavailable.

## Probe the limits

- Race six different first writes, then six revisions based on the winner. Require one success per phase and compare the saved value with the winner.
- Use the same entry with two scopes differing only by case. Replace in one and verify the other.
- Shorten a TTL, replace and confirm the remaining time does not increase. Expire it explicitly and reject stale removal or replacement.
- Stage a foreign body under the right address. A direct read fails. A stale comparison must leave the bytes untouched.

## Evidence for review

```sh
export FJELL_REDIS_URL=redis://127.0.0.1:6379
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo && cargo package --locked --list
```

The example updates registration zero to shirt 17, reads it back and removes only its own matching record.

The Lua script needs GET, SET, DEL and EVAL. Document the server, persistence and eviction settings separately. The suite uses standalone loopback Redis and does not exercise failover or cluster routing.

Return the commit, observed pass/fail counts, one positive and one negative case, plus any unverified behavior. Never paste the connection string, document, physical address or customer identifiers.
