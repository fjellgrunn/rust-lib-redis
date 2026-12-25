# Verify fjell-lib-redis 0.1.0

## Reproduce from source

[Baseline 0.1.0 at 3b10ca18e5c4](https://github.com/fjellgrunn/rust-lib-redis/tree/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4) · [Evidence file](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs)

Run source checks only from a clean, trusted checkout. An installed package may omit the test suite. Read the test file, fixtures, hooks and service requirements before running any commands. Installation may download dependencies and execute project build steps.

Use Rust 1.89+ and the checked lockfile. Inspect feature flags and ignored cases. Test optional drivers independently. Set FJELL_REDIS_URL only for disposable loopback Redis with scripting and KEEPTTL. Tests write and expire keys.

```sh
cargo test --locked --test store
```

## Test the consumer separately

The following is a proposed application exercise. The linked source check covers one part of the problem. It cannot certify the consuming application.

1. Use an isolated Redis instance. Set an expiry, replace the value conditionally and observe both its contents and remaining lifetime.
2. **Observe success.** Only the intended value changes. The key is still expiring. A subsequent miss can be reconciled from the designated authority.
3. **Break one assumption.** Race two creates or replay a stale remove. Check one winner and no unintended deletion. Expire the copy and verify that the authority still holds the Item.
4. **Check the boundary.** Require the supported scripting and TTL behavior. A TTL is no permission check. This adapter does not supply cross-key transactions or child enumeration.

Start with an assertion that fails for the intended reason. A missing tool, permission failure or skipped case cannot serve as that failure. Restore the correct implementation, repeat both checks and keep the failing fixture in the suite.

## Handoff

Show the TTL category before and after, conflict outcome and fallback count using only synthetic data.

Record the revision, runtime, command, exit status and skipped services. Separate the observed baseline, the observed application result and what remains unverified. Stop when the version or surface differs from the one reviewed. Request an updated source reference before proceeding.

[Integration](use.md) · [Machine contract](../FJELL_AGENT.json)
