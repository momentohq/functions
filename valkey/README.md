# momento-functions-valkey

Host interfaces for talking to Valkey from Momento Functions: managed clusters and Momento
databases.

There are two layers:

* [`Client`] sends any command the host allows and gives you the raw reply.
* [`Database`] wraps a database client with one method per legacy Momento cache API
  (scalars, dictionaries, sets, lists and sorted sets). Each method builds the single RESP
  command that does the job and decodes the reply.

## Raw commands

```rust,no_run
use momento_functions_valkey::{get_managed_cluster_client, Command, Value};

let client = match get_managed_cluster_client("my-cluster") {
    Ok(client) => client,
    Err(e) => {
        eprintln!("no cluster client: {e}");
        return;
    }
};
match client.command(Command::get("my_key")) {
    Ok(Value::Data(data)) => println!("{} bytes", data.into_bytes().len()),
    Ok(Value::Nil) => println!("not found"),
    Ok(_) => println!("unexpected reply"),
    Err(e) => eprintln!("command failed: {e}"),
}
```

On a database client, Valkey's own error replies, such as `WRONGTYPE`, come back as
`Value::SimpleError`, not as an `Err`. A managed cluster client reports them as
`ValkeyError::Other` instead, and may answer in RESP3, so replies can be shaped differently than
on a database. The host only runs commands it knows and has enabled. Scripting (`EVAL`, `FCALL`),
transactions (`MULTI`/`EXEC`), `SELECT`, `AUTH` and `HELLO` are rejected.

## Momento databases

```rust,no_run
use std::time::Duration;
use momento_functions_valkey::{Database, ScoreBound, SortedSetOrder};

let database = match Database::connect("my-database") {
    Ok(database) => database,
    Err(e) => {
        eprintln!("no database client: {e}");
        return;
    }
};

// Scalars
let _ = database.set("greeting", "hello", Some(Duration::from_secs(60)));
let _greeting: Result<Option<String>, _> = database.get("greeting");

// Dictionaries are hashes, sets are sets
let _ = database.dictionary_set_fields("user:1", [("name", "ada"), ("role", "admin")]);
let _ = database.set_add_elements("tags", ["rust", "wasm"]);

// A leaderboard
let _ = database.sorted_set_put_elements("scores", [("ada", 42.0), ("grace", 57.5)]);
let _top = database.sorted_set_fetch_by_rank("scores", None, Some(10), SortedSetOrder::Descending);
let _in_range = database.sorted_set_fetch_by_score(
    "scores",
    ScoreBound::Inclusive(40.0),
    ScoreBound::Unbounded,
    SortedSetOrder::Ascending,
    None,
    None,
);
```

A TTL must be between 1 millisecond and 100 years; anything else is rejected with
`DatabaseError::InvalidArgument` before it is sent. `ttl: None` means no expiry, which is
Valkey's behavior. Setting a key without a TTL, including `set_if_present`, clears the TTL it
had. Ranges follow Momento: the start is inclusive, the end is exclusive, and negative indexes
count from the back.

### Supported

One method, one RESP command.

| Momento API | `Database` method | RESP |
|---|---|---|
| get | `get` | `GET` |
| set | `set` | `SET k v [PX ms]` |
| setIfAbsent | `set_if_absent` | `SET k v NX [PX ms]` |
| setIfPresent | `set_if_present` | `SET k v XX [PX ms]` |
| setIfEqual | `set_if_equal` | `SET k v IFEQ cmp [PX ms]` |
| delete | `delete` | `DEL` |
| deleteIfEqual | `delete_if_equal` | `DELIFEQ` |
| increment | `increment` | `INCRBY` |
| getBatch | `get_batch` | `MGET` |
| setBatch (no TTL) | `set_batch` | `MSET` |
| itemGetType | `item_get_type` | `TYPE` |
| itemGetTtl | `item_get_ttl` | `PTTL` |
| updateTtl | `update_ttl` | `PEXPIRE` |
| increaseTtl | `increase_ttl` | `PEXPIRE ... GT` |
| decreaseTtl | `decrease_ttl` | `PEXPIRE ... LT` |
| keyExists | `key_exists` | `EXISTS` |
| flushCache | `flush` | `FLUSHDB` |
| dictionaryFetch | `dictionary_fetch` | `HGETALL` |
| dictionaryGetField | `dictionary_get_field` | `HGET` |
| dictionaryGetFields | `dictionary_get_fields` | `HMGET` |
| dictionarySetField(s) | `dictionary_set_field`, `dictionary_set_fields` | `HSET` |
| dictionaryIncrement | `dictionary_increment` | `HINCRBY` |
| dictionaryRemoveField(s) | `dictionary_remove_field`, `dictionary_remove_fields` | `HDEL` |
| dictionaryLength | `dictionary_length` | `HLEN` |
| setAddElement(s) | `set_add_element`, `set_add_elements` | `SADD` |
| setRemoveElement(s) | `set_remove_element`, `set_remove_elements` | `SREM` |
| setFetch | `set_fetch` | `SMEMBERS` |
| setContainsElement(s) | `set_contains_element`, `set_contains_elements` | `SISMEMBER`, `SMISMEMBER` |
| setLength | `set_length` | `SCARD` |
| setPop | `set_pop` | `SPOP` |
| setSample | `set_sample` | `SRANDMEMBER` |
| listPushFront / Back (no truncate) | `list_push_front`, `list_push_back` | `LPUSH`, `RPUSH` |
| listConcatenateFront / Back (no truncate) | `list_concatenate_front`, `list_concatenate_back` | `LPUSH` (reversed), `RPUSH` |
| listPopFront / Back | `list_pop_front`, `list_pop_back` | `LPOP`, `RPOP` |
| listFetch | `list_fetch` | `LRANGE` |
| listLength | `list_length` | `LLEN` |
| listRemoveValue | `list_remove_value` | `LREM l 0 v` |
| listRetain | `list_retain` | `LTRIM` |
| sortedSetPutElement(s) | `sorted_set_put_element`, `sorted_set_put_elements` | `ZADD` |
| sortedSetIncrementScore | `sorted_set_increment_score` | `ZINCRBY` |
| sortedSetGetScore(s) | `sorted_set_get_score`, `sorted_set_get_scores` | `ZSCORE`, `ZMSCORE` |
| sortedSetGetRank | `sorted_set_get_rank` | `ZRANK`, `ZREVRANK` |
| sortedSetFetchByRank | `sorted_set_fetch_by_rank` | `ZRANGE ... [REV] WITHSCORES` |
| sortedSetFetchByScore | `sorted_set_fetch_by_score` | `ZRANGE ... BYSCORE [REV] [LIMIT] WITHSCORES` |
| sortedSetRemoveElement(s) | `sorted_set_remove_element`, `sorted_set_remove_elements` | `ZREM` |
| sortedSetLength | `sorted_set_length` | `ZCARD` |
| sortedSetLengthByScore | `sorted_set_length_by_score` | `ZCOUNT` |

Methods that take several keys, fields, members or elements reject an empty input with
`DatabaseError::InvalidArgument` instead of sending a command Valkey would refuse.

### Not supported

Functions can't send pipelines, and the host rejects `MULTI`/`EXEC` and `EVAL`. These legacy
Momento APIs need one of those, or have no RESP equivalent, so they are not provided.

| Momento API / option | Why |
|---|---|
| `CollectionTtl` (ttl, refresh-on-write) on any dictionary, set, list or sorted set write; a TTL on `increment` / `dictionaryIncrement` | Needs a second `PEXPIRE` applied atomically. Call `Database::update_ttl` afterwards, which is not atomic. Field-level TTLs (`HSETEX`) work through raw commands. |
| `truncate...ToSize` on list pushes and concatenations | Needs a push and an `LTRIM` atomically. |
| List pops that return the list length | Needs a second `LLEN`. |
| listErase (index ranges) | No single command; needs `LSET` and `LREM`, or a script. |
| setIfNotEqual, setIfPresentAndNotEqual, setIfAbsentOrEqual | `SET` only has `NX`, `XX` and `IFEQ`, they can't be combined, and there is no "not equal". Needs a script. |
| getWithHash, setIfHash | Momento-specific value hashing; Valkey has no equivalent. |
| keysExist (a boolean per key) | `EXISTS k1 k2` returns a count. Needs one call per key, or a pipeline. |
| setBatch with a TTL | `MSET` has no expiry. Needs a pipeline. |
| sortedSetUnionStore | `ZUNIONSTORE` is not allowed by the host. |
| Telling a missing collection from an empty range in `list_fetch` and the sorted set fetches | Valkey deletes empty collections, so both come back as an empty `Vec`. |
| Topics (publish, subscribe) | Not a host interface for Functions. |
| Control plane (createCache, listCaches, ...) | Not available from Functions. |

### Multiple keys

Keys may live in different slots. The host splits a multi-slot `MGET` or `MSET` into one command
per slot, and `get_batch` still returns its results in request order. A multi-slot `set_batch`
is therefore not atomic. Keep keys that must change together under one `{hash tag}`.

### Consistency

Reads are not guaranteed to see your own earlier writes. The host may serve read-only commands
from a replica in the same availability zone, which can briefly lag the primary, and `get` may
be served from the database's gateway cache when one is configured. Don't branch on a read that
immediately follows the write it is meant to confirm; the reply to the write itself (for example
`SetIfResult`) is authoritative.

### Permissions

`Database::flush` runs `FLUSHDB`, which needs write permission on the whole database, all of its
items. A role scoped to some items gets `PermissionDenied`.
