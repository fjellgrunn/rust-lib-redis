# Source map · fjell-lib-redis 0.1.0

Check `fjell-lib-redis` in Cargo.lock. The default crate name in source is `fjell_lib_redis`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`RedisStore`](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/src/lib.rs#L24) · declaration

Supply a connection, a compatible StoreCodec and an explicit expiry policy. Re-read with an independent connection. Validate the lifetime on the server after a conditional replacement.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`store_contract`](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs#L49)
- [`concurrent_create_and_compare`](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs#L84)
- [`expiry_and_permanent_records`](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs#L122)
- [`malformed_and_misrouted`](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs#L157)

The [reference file](https://github.com/fjellgrunn/rust-lib-redis/blob/3b10ca18e5c45938c74a86af96ea6a2355d3b3d4/tests/store.rs) comes from `3b10ca18e5c45938c74a86af96ea6a2355d3b3d4`. Its SHA-256 is `a0abf9ab5fdf97f525bb7b01ea2bef21d8f5ed0580ca018f0d96d2212abaa3e1`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Race two creates or replay a stale remove. Check one winner and no unintended deletion. Expire the copy and verify that the authority still holds the Item.

[Run the source checks](verify.md) · [Plan an integration](use.md)
