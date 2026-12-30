# Protocol-API
Rust Axum Server for Alien Protocol  webapp

##  Teck-Stack 

-  Axum 
-  PostgreSQL
-  SQLx TypeORM 
-  Redis Caching
 
## Logging

The server uses `tracing` for startup messages, HTTP requests and responses,
and server errors. HTTP logs include response status and latency. Request
headers are excluded to avoid logging authorization credentials.

Run with the default filter (`info,tower_http=debug`):

```sh
cargo run
```

To enable application debug logs, set `RUST_LOG` in the shell before startup:

```sh
RUST_LOG=info,protocol_api=debug,tower_http=debug cargo run
```

Add structured events in Rust with, for example:

```rust
tracing::info!(service = "stellar", "Health check succeeded");
```
  
