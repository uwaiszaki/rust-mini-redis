# Mini-Redis

A lightweight Redis clone implementation in Rust, supporting the RESP (Redis Serialization Protocol) for full compatibility with standard Redis clients.

## Features

- ✅ **RESP Protocol** - Full compatibility with `redis-cli` and Redis client libraries
- ✅ **Async/Await** - Built on Tokio for high-performance async networking
- ✅ **Concurrent Connections** - Handle multiple clients simultaneously
- ✅ **TTL Support** - Set expiration times on keys
- ✅ **Efficient Memory** - Reference-counted data sharing with `Bytes` for minimal copying

## Supported Commands

| Command | Description | Example |
|---------|-------------|---------|
| `PING` | Test connection | `PING` → `PONG` |
| `SET` | Set a key-value pair | `SET key value [ttl]` |
| `GET` | Get value by key | `GET key` |
| `DEL` | Delete a key | `DEL key` |
| `EXISTS` | Check if key exists | `EXISTS key` → `1` or `0` |
| `QUIT` | Close connection | `QUIT` |

## Getting Started

### Prerequisites

- Rust 1.70+ (2024 edition)
- Cargo

### Build

```bash
cargo build --release
```

### Run Server

```bash
cargo run
```

The server will start listening on `127.0.0.1:8080`.

## Usage

### Using redis-cli

```bash
# Connect to mini-redis
redis-cli -p 8080

# Test connection
127.0.0.1:8080> PING
PONG

# Set a key
127.0.0.1:8080> SET mykey "Hello World"
OK

# Get a key
127.0.0.1:8080> GET mykey
"Hello World"

# Set with TTL (seconds)
127.0.0.1:8080> SET tempkey "expires" 60
OK

# Check existence
127.0.0.1:8080> EXISTS mykey
(integer) 1

# Delete a key
127.0.0.1:8080> DEL mykey
OK
```

### Using any Redis client library

Mini-Redis is compatible with standard Redis client libraries:

```rust
// Rust
let client = redis::Client::open("redis://127.0.0.1:8080/")?;
let mut con = client.get_connection()?;
con.set("key", "value")?;
let result: String = con.get("key")?;
```

```python
# Python
import redis
r = redis.Redis(host='localhost', port=8080)
r.set('key', 'value')
print(r.get('key'))
```

## Architecture

```
┌─────────────────┐
│  TCP Listener   │  Accepts connections on 127.0.0.1:8080
└────────┬────────┘
         │
┌────────▼────────┐
│   RespCodec     │  Encodes/Decodes RESP protocol
└────────┬────────┘
         │
┌────────▼────────┐
│  Command Router │  Dispatches to command handlers
└────────┬────────┘
         │
┌────────▼────────┐
│  Storage (Db)   │  In-memory HashMap with RwLock
└─────────────────┘
```

### Key Components

- **`protocol/codec.rs`** - RESP protocol encoder/decoder
- **`net/listner.rs`** - TCP listener and connection handler
- **`commands/`** - Individual command implementations
- **`storage/db.rs`** - Thread-safe in-memory storage with TTL support

## Benchmarking

_Coming soon..._

## Future Enhancements

- [ ] Persistence (RDB/AOF)
- [ ] Replication
- [ ] Pub/Sub
- [ ] Additional data structures (Lists, Sets, Hashes)
- [ ] More commands (INCR, DECR, LPUSH, RPUSH, etc.)
- [ ] Clustering support

## License

MIT

## Acknowledgments

Built as a learning project to understand:
- RESP protocol implementation
- Network protocol design
