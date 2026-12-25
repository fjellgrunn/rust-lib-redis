//! Single-key reads and guarded writes. Every operation is one server request.
#![forbid(unsafe_code)]

use fjell_core::{Reader, Store};
use fjell_store_codec::StoreCodec;
use fjell_types::{Error, Item, Key, Result, check};
use fjell_validation::same_identity;
use redis::{ConnectionLike, cmd};

const CHANGE: &str = r#"
local body = redis.call("GET", KEYS[1])
if body ~= ARGV[1] then return 0 end
if #ARGV == 1 then return redis.call("DEL", KEYS[1]) end
redis.call("SET", KEYS[1], ARGV[2], "KEEPTTL")
return 1
"#;

fn backend(error: redis::RedisError) -> Error {
    Error::Backend("Redis", Box::new(error))
}

/// Own a synchronous connection or borrow one for the life of a store.
/// Pass a TTL in milliseconds to expire newly created keys.
pub struct RedisStore<C> {
    connection: C,
    codec: StoreCodec,
    ttl_ms: Option<u32>,
}

impl<C: ConnectionLike> RedisStore<C> {
    pub fn new(connection: C, codec: StoreCodec, ttl_ms: Option<u32>) -> Result<Self> {
        check(
            ttl_ms.is_none_or(|v| (1..=2_147_483_647).contains(&v)),
            "invalid TTL",
        )?;
        Ok(Self {
            connection,
            codec,
            ttl_ms,
        })
    }
    pub fn into_inner(self) -> C {
        self.connection
    }

    fn change(&mut self, expected: &Item, next: Option<&Item>) -> Result<()> {
        let record = self.codec.pack(expected)?;
        let mut request = cmd("EVAL");
        request
            .arg(CHANGE)
            .arg(1)
            .arg(&record.address)
            .arg(&record.body);
        if let Some(replacement) = next {
            same_identity(expected, replacement)?;
            request.arg(self.codec.pack(replacement)?.body);
        }
        match request
            .query::<i64>(&mut self.connection)
            .map_err(backend)?
        {
            1 => Ok(()),
            0 => Err(Error::Conflict),
            _ => Err(Error::Invalid("unexpected Redis response")),
        }
    }
}

impl<C: ConnectionLike> Reader for RedisStore<C> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let value = cmd("GET")
            .arg(self.codec.address(key)?)
            .query::<Option<Vec<u8>>>(&mut self.connection)
            .map_err(backend)?;
        value
            .map(|bytes| {
                let body = std::str::from_utf8(&bytes)
                    .map_err(|_| Error::Invalid("invalid UTF-8 in Redis record"))?;
                self.codec.unpack(body, Some(key))
            })
            .transpose()
    }
}

impl<C: ConnectionLike> Store for RedisStore<C> {
    fn create(&mut self, item: &Item) -> Result<()> {
        let p = self.codec.pack(item)?;
        let mut request = cmd("SET");
        request.arg(&p.address).arg(p.body).arg("NX");
        if let Some(ms) = self.ttl_ms {
            request.arg("PX").arg(ms);
        }
        match request
            .query::<Option<String>>(&mut self.connection)
            .map_err(backend)?
            .as_deref()
        {
            Some("OK") => Ok(()),
            None => Err(Error::Duplicate),
            _ => Err(Error::Invalid("unexpected Redis response")),
        }
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        self.change(expected, Some(replacement))
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        self.change(expected, None)
    }
}
