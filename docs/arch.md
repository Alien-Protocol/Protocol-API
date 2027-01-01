# Alien Protocol backend architecture

Status: proposed implementation plan, based on the existing backend and contract source reviewed on 2027-01-01. This document does not mean the proposed endpoints or workers are implemented.

## 1. Scope and evidence

Build on this repository's Rust + Axum backend. Start with a modular monolith and a separately runnable worker from the same codebase. PostgreSQL stores indexed data and application records; Valkey provides disposable caching and rate limits; Stellar/Soroban remains the authority for protocol state.

Reviewed contract checkout: `/home/ryzen/Desktop/Alien-Protocol`, branch `drip`, clean working tree at `33abf90f578eb502f13acbe8e4f7455cf42a51bb`. This source revision is not proof of what is deployed on Testnet. Before enabling transactions, verify network, deployed contract IDs, executable hashes, interfaces, and cross-contract configuration.

Sources:

- [Upstream repository](https://github.com/Alien-Protocol/Alien-Protocol), also checked through GitHub.
- Local contract source at the revision above: `contracts/{collateral-vault,lending-pool,oracle-adapter,liquidation-engine}/src/lib.rs` and each contract's `events.rs`.
- Local contract `contracts/shared/src/types.rs`, `contracts/lending-pool/src/{borrow,debt}.rs`, and `docs/arch.md`.
- Backend [Cargo.toml](../Cargo.toml), [configuration](../src/config.rs), [router](../src/router.rs), [state](../src/state.rs), and [migration](../migrations/1_migration.sql).

Use source and the deployed contract specification to resolve documentation discrepancies. For example, the reviewed engine exposes `liquidate(liquidator, user, max_repay_amount)`; do not copy the different illustrative signature in its architecture diagram.

## 2. Current backend

| Area | Observed state | Next change |
| --- | --- | --- |
| HTTP | `/` and `/health`, Axum routing and tracing | Versioned domain routes, request limits, OpenAPI |
| Infrastructure | PostgreSQL pool, Valkey client, Soroban client, shared HTTP client | Timeouts, adapter interfaces, dependency readiness |
| Domain modules | Empty vault, lending, oracle, liquidation modules | Typed reads and transaction preparation |
| Configuration | `DATABASE_URL`, `VALUEKEY_URL`, `RPC_URL`, four positional `CONTRACT_IDS`, `PORT` | Named contracts, network identity, validated settings |
| Startup | Listener hardcodes port 3000 despite reading `PORT` | Bind configured host/port; graceful shutdown |
| Database | `wallet(address, chain, name)` without primary key | Add network-scoped keys and protocol projections |
| Errors | Central mapping and generic server-error responses | Stable error codes, request IDs, upstream failure distinctions |
| CORS | Fixed localhost origin | Environment-specific origin allowlist |

SQLx is the database access library; TypeORM is not part of this Rust application. This document replaces the previous generated contract diagram; its useful module breakdown is retained below.

## 3. System layout

```mermaid
flowchart LR
    UI[Web application] --> API[Axum API]
    UI <--> Wallet[User wallet: authorize and sign]
    API --> DB[(PostgreSQL)]
    API --> Cache[(Valkey)]
    API --> RPC[Stellar RPC]
    Worker[Indexing and reconciliation worker] --> RPC
    Worker --> DB
    Worker --> Cache
    RPC --> Vault[Collateral vault]
    RPC --> Pool[Lending pool]
    RPC --> Oracle[Oracle adapter]
    RPC --> Engine[Liquidation engine]
```

The API validates inputs, reads state, prepares unsigned transactions, optionally relays validated signed envelopes, and serves history. The worker indexes confirmed events, tracks submitted transactions, refreshes projections, and reconciles state. Both share domain types and contract adapters.

The deployment factory belongs to deployment tooling, not the normal user request path. An autonomous liquidation signer and oracle publisher are separate, optional operator services, outside the first release.

## 4. Ownership and trust boundaries

| Owner | Authoritative responsibility |
| --- | --- |
| Vault | Collateral custody, asset configuration, positions, withdrawal checks |
| Pool | Liquidity, supplier accounting, debt, interest, borrow/repay rules |
| Oracle | Accepted prices, configured providers, freshness rules |
| Engine | Liquidation eligibility and atomic settlement |
| Backend | Request records, indexed history, profiles if added, API policy |
| User wallet | User authorization and transaction signing |

Never update authoritative balances in SQL when an HTTP request succeeds. Only confirmed ledger results can update protocol projections. SQL and cached health metrics are views of chain state, not permission to borrow or liquidate. Contract simulation and execution enforce the current rules.

The public backend holds no user secret keys or protocol administrator key. Asset display metadata does not establish issuer eligibility, legal ownership, or collateral support. The initial scope assumes already-issued assets accepted by the deployed vault; issuance, identity verification, and redemption workflows need separate requirements if the product later needs them.

### Contract internals to consult during implementation

The previous diagram usefully separated contract entry points, domain logic, and storage. Keep that distinction when building adapters and diagnosing simulation errors. Paths below are relative to the reviewed `Alien-Protocol/contracts/` checkout, not this backend repository.

| Area | Source files | Backend relevance |
| --- | --- | --- |
| Collateral vault | `collateral-vault/src/{assets,position,risk,storage}.rs` | Asset configuration, position decoding, and risk-check behavior |
| Lending pool | `lending-pool/src/{liquidity,borrow,repay,debt,storage}.rs` | Supplier balances, borrowing limits, repayment allocation, and accrued debt |
| Oracle adapter | `oracle-adapter/src/sources.rs`, `sep40.rs`, `storage.rs`, `oracle/push.rs`, `oracle/storage.rs` | Provider selection, SEP-40 reads, pushed observations, and stored-price paths |
| Liquidation engine | `liquidation-engine/src/{liquidate,storage,types}.rs` | Settlement behavior and result decoding |
| Shared valuation | `shared/src/{valuation,types}.rs` | Decimal normalization, rounding, and shared DTO semantics |

Use shared valuation behavior as the reference for display calculations and test fixtures, while keeping contract simulation authoritative for risk decisions. The old diagram also included `liquidation-engine/src/auction.rs`, which is absent from the reviewed checkout; auction support remains outside the verified API scope.

## 5. Modules and contract adapters

Keep existing `src/modules/` and `src/infra/`. Add files as each feature needs them:

```text
src/
  main.rs, app.rs, router.rs, config.rs, state.rs, error.rs
  bin/worker.rs
  modules/
    shared/          # Health, amounts, pagination, API error types
    vault/           # routes.rs, dto.rs, service.rs, repository.rs
    lending/        # Pool data, borrower and supplier reads
    oracle/         # Prices, timestamps, freshness
    liquidation/    # Eligibility and candidate views
    transactions/   # Prepare, submit, track
    activity/       # Paginated indexed history
    auth/           # Later: private profile/preferences access
  infra/
    database.rs, valkey.rs, soroban.rs
    contracts/      # Typed bindings/encoding per verified ABI
  workers/
    indexer.rs, reconciler.rs, transaction_tracker.rs
migrations/
tests/              # API, database, RPC fixtures, Testnet integration
```

Handlers parse DTOs; services coordinate adapters and repositories; repositories own SQL. Do not invoke the Stellar CLI as a subprocess for each HTTP request. First prove the installed Soroban client can simulate, assemble, submit, decode results, and page events; add compatible XDR tooling only where needed.

### Contract mapping verified from local Rust entry points

| Feature | Contract calls |
| --- | --- |
| Wallet collateral | Vault `get_position(user)`, `get_position_balance(user, asset)` |
| Asset risk parameters | Vault `is_supported_asset(asset)`, `get_asset_config(asset)` |
| Position discovery | Vault `get_positions_page(offset, limit)`; maximum 64 per page |
| Debt and credit | Pool `get_debt(user)`, `get_user_debt(user)`, `calculate_limit(user)` |
| Health | Vault `get_health_factor(user)` or `health_factor_for_debt(user, debt)` |
| Market state | Pool `get_borrow_asset`, `get_total_supply`, `get_total_borrowed`, `get_available_liquidity`, `get_utilization_bps`, `get_interest_rate_bps` |
| Supplier balance | Pool `get_user_supply(user)` |
| Prices | Oracle `get_price_or_fail(asset)`, `get_display_price(asset)`, `is_price_fresh(asset)`, `get_price_sources(asset)` |
| Collateral actions | Vault `deposit(user, asset, amount)`, `withdraw(user, asset, amount)` |
| Liquidity actions | Pool `supply(user, amount)`, `withdraw_liquidity(user, amount)` |
| Borrower actions | Pool `borrow(user, asset, amount)`, `repay(user, asset, amount)` |
| Liquidation reads | Engine `is_liquidatable(user)`, `calculate_partial_repayment(user)` |
| Liquidation action, later | Engine `liquidate(liquidator, user, max_repay_amount)` |

Important semantics:

- `calculate_limit` is maximum total debt, not additional credit. Display headroom as `max(0, limit - current_debt)`, bounded by available liquidity, and label it an estimate pending simulation.
- `get_debt` and `get_user_debt` accrue interest internally. Use simulation for HTTP reads; its writes are not committed. Return the simulation ledger/time and never claim that a GET persisted interest.
- Supplier balances use contract share accounting. Use `get_user_supply`; deposits minus withdrawals do not represent current redeemable value.
- Preserve token precision and oracle precision separately. Encode `i128` amounts as decimal integer strings in JSON and `NUMERIC(39,0)` in PostgreSQL, with signed-i128 bounds checked in Rust. Avoid floating point.
- Health is in basis points. Handle the debt-free `i128::MAX` sentinel explicitly, for example `health_factor_bps: null, debt_free: true`, rather than serializing infinity.
- Price timestamp units depend on the adapter path. Normalize through a tested decoder using source configuration, preserving raw values and units. `get_display_price` can be absent or stale; it is never a risk approval.
- GET aggregation across multiple simulations may span ledgers. Expose ledger ranges or per-component metadata rather than pretending the result is one atomic snapshot.

## 6. Proposed HTTP API

All routes below are planned. Existing `/health` can remain during migration. Use `/api/v1` for product endpoints.

| Method and route | Result |
| --- | --- |
| `GET /health/live` | Process liveness, independent of upstream availability |
| `GET /health/ready` | Bounded dependency checks and indexer readiness |
| `GET /api/v1/protocol` | Network, verified contracts, pause state, synchronization status |
| `GET /api/v1/assets` | Known assets and verified support/configuration |
| `GET /api/v1/assets/{asset}/price` | Price, decimals, observation time, freshness and provenance |
| `GET /api/v1/markets` | Configured pool summary; start with one pool |
| `GET /api/v1/wallets/{address}/position` | Collateral, debt, credit limit and health |
| `GET /api/v1/wallets/{address}/supply` | Redeemable supplier balance |
| `GET /api/v1/wallets/{address}/activity?cursor=...&limit=...` | Confirmed event history and completeness metadata |
| `POST /api/v1/transactions/prepare` | Validated action, unsigned XDR, fees, authorization requirements, expiry |
| `POST /api/v1/transactions/submit` | Relay a supported signed transaction; return hash and pending state |
| `GET /api/v1/transactions/{hash}` | Pending, confirmed success, confirmed failure, expired, or unresolved status |
| `GET /api/v1/liquidations/candidates` | Later: indexed candidates requiring live eligibility checks |

Preparation accepts a typed action enum: `deposit`, `withdraw`, `supply`, `withdraw_liquidity`, `borrow`, `repay`. Example fields: `action`, `wallet`, `asset` where required, and `amount` as a base-unit string. Derive contract IDs from server configuration, not request-provided arbitrary targets. Validate borrow assets against pool configuration.

Responses include a request ID and applicable network, source, ledger, observation time, staleness, and index completeness metadata. Use bounded cursor pagination. Errors have a stable code plus safe message: invalid input (400), unsupported/invalid action (422), preparation conflict (409), throttled (429), and unavailable dependencies (503). Simulation failures must not become fabricated zero balances or healthy positions.

Public chain reads and unsigned preparation do not need profile login. Add authentication only when storing private preferences or profiles: use a maintained Stellar-compatible challenge verifier, one-use expiring challenges bound to domain/network, and documented supported account types. Wallet connection alone is not authentication. Transaction authorization is still validated on-chain.

## 7. Transaction lifecycle

1. Validate the action, address, network, asset, positive amount, precision, pause state, and request limits.
2. Fetch current account sequence and state. Simulate the exact invocation, assemble its footprint/resources/fees, and capture required Soroban authorizations. Report restoration requirements explicitly when archived state blocks execution.
3. Store a short-lived preparation record bound to the exact transaction body, network, action, source, expiry, and an idempotency key. Return unsigned XDR plus a readable action summary.
4. The wallet signs the required authorization entries and envelope. Support the installed wallet's authorization flow explicitly; if authorization changes require re-simulation, complete assembly before final envelope signing.
5. On submission, enforce size and fee limits and compare the signed transaction body with the prepared intent. Reject changed operations, network, recipients, or amounts. Relay only supported envelope types and required authorization patterns.
6. Persist the deterministic hash and submission attempt durably. A worker polls for a confirmed result. RPC acceptance is pending, not settlement; timeouts remain unresolved until reconciled.
7. Confirmed results and events update projections and invalidate related caches. Repeated identical submissions return the same record; an idempotency key reused with a different payload returns 409.

Sequence collisions or expired preparations require fresh preparation and signatures. Never silently alter a signed transaction. If a request times out, query its hash before retrying the same envelope. Do not create a new spending intent automatically. The submission service must not become an unrestricted RPC proxy.

## 8. Database and indexing

All protocol keys include network identity and the relevant contract/pool. Start with these tables and add indexes around actual queries:

| Table | Key and purpose |
| --- | --- |
| `wallets` | `(network, address)`; optional display profile, not custody |
| `protocol_contracts` | `(network, role, contract_id)`; verified hash/version and activation ledger |
| `assets` | `(network, vault_id, asset_id)`; token/oracle decimals and support/configuration |
| `chain_events` | Unique `(network, event_id)`; contract, ledger, transaction hash, raw payload, decoded type/version |
| `indexer_checkpoints` | `(network, stream)`; cursor, completed ledger, deployment/start ledger |
| `collateral_balances` | `(network, vault_id, wallet, asset_id)`; amount and observed ledger |
| `debt_snapshots` | `(network, pool_id, wallet)`; principal, interest, accrual time, observed ledger |
| `supply_snapshots` | `(network, pool_id, wallet)`; observed redeemable amount and ledger |
| `price_snapshots` | Network/asset/oracle/observation identity; raw price, units, timestamp, freshness |
| `transaction_requests` | Request ID, unique network/hash when available, intent, status, bounded XDR retention |
| `idempotency_keys` | Scoped key, payload fingerprint, request ID, expiry |

Add appropriate unique constraints, foreign keys and `(network, wallet, ledger, event_id)` activity indexes. Deduplicate existing wallet rows before adding keys through a new migration; do not edit an already-applied migration. Provide SQLx migrations and a release migration step.

Indexer algorithm:

1. Establish a deployment ledger or explicit snapshot baseline and record history coverage. Discover assets from trusted configuration and `AssetAdded`/`AssetRemoved` events, verifying each against the vault.
2. Poll the configured contracts with bounded RPC event pagination. Decode actual emitted topic/data XDR from fixtures; Rust event type names alone are not a wire-format specification.
3. Store confirmed raw events, decoded activity, affected projections or durable refresh jobs, and the checkpoint atomically in PostgreSQL. Deduplicate by stable network/event identity. Advance only after durable commit; restart safely after interruption.
4. Index vault `Deposited`, `Withdrawn`, `CollateralSeized` and configuration events; pool `Supplied`, `LiquidityWithdrawn`, `Borrowed`, `Repaid`; oracle `PriceUpdated` and configuration events; engine `Liquidated`.
5. Periodically re-read affected and active positions, supplier balances, debt and prices. Interest and externally sourced oracle prices can change without a corresponding protocol event. Event arithmetic alone is insufficient.
6. Preserve unknown events and mark decoding/projection gaps; do not claim synchronization until the gap is resolved and replayed.

Vault offset pagination can move users when positions close. Reconcile overlapping/repeated scans with events and known addresses; do not assume a long scan observes a fixed ledger. Prefer bounded pages over `get_all_positions`. Supplier discovery requires events, known wallets, or a verified snapshot; the position list alone is insufficient.

Provider event retention is finite and must be measured for the selected RPC. If a cursor expires, stop claiming complete history, alert, and backfill from an archival source. A current-state resnapshot can restore current views but cannot recover lost historical activity. Store coverage start/gaps explicitly. Testnet resets create a new deployment epoch and require deliberate rebootstrap.

## 9. Cache, reliability, and operations

- Namespace cache entries by network, contract/version, and query identity. Use short configurable TTLs for UI reads; prices also carry observation freshness. Never treat cache TTL as oracle freshness.
- Invalidate affected wallet/pool/asset keys after confirmation and configuration changes. Valkey is disposable; PostgreSQL and RPC remain recovery sources. If cache-based rate limits fail, use a bounded local fallback or reject expensive routes.
- Start with one API process, one worker, PostgreSQL, and Valkey. Use a database lock/lease to prevent duplicate ownership of an indexing stream. Separate containers can use the same application image.
- Configure database/cache/RPC URLs, network passphrase, named contract IDs, deployment/start ledger, bind address, CORS origins, request/RPC timeouts, rate limits, and maximum index lag. Rename `VALUEKEY_URL` to `VALKEY_URL` with a documented transition.
- Log request IDs, route, status, latency, ledger/cursor lag and transaction hash. Redact credentials, authorization headers, private challenges, and raw signed envelopes. Avoid logging `Config`/`AppState` via their current `Debug` implementations.
- Monitor RPC latency/error rate, oldest pending transaction, event lag, stale prices, reconciliation discrepancies, database connections and worker failures. Separate liveness from readiness so upstream failure does not cause restart loops.
- Apply TLS at ingress, explicit CORS, bounded body sizes, query limits, timeouts, and separate rate limits for costly simulation/submit routes. Restrict administrative operations to separate operator tooling.
- Maintain backups and rehearse restoration plus replay. Handle archived Soroban state and contract TTL maintenance through an operator runbook; do not automatically use administrator signing credentials in the public API.

## 10. Delivery boundary

First deliver a Testnet backend that can read one real wallet, prepare and track the six supported user actions, and serve indexed activity with honest freshness/coverage. Keep automated liquidation, auctions, swaps, price publishing, multiple pools/networks, notifications, and private profiles for later requirements. The previous contract diagram's auction nodes are not evidence of a callable auction API in the inspected engine.

Validation must cover integer precision, contract DTO decoding, failed/stale oracle reads, simulation authorization, transaction ambiguity and idempotency, event replay, worker restart, and database migrations. End-to-end testing uses funded Testnet wallets and the verified deployed contract set. No live deployment or transaction was performed while writing this plan.

See [todo.md](todo.md) for the implementation order and completion criteria.
