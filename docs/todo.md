# Backend implementation checklist

This is the execution plan for [arch.md](arch.md). Unchecked items are planned work, not completed features. Start with Testnet and the existing Rust/Axum stack. The protocol source used for planning is the local `Alien-Protocol` checkout at `33abf90f578eb502f13acbe8e4f7455cf42a51bb`; verify deployed compatibility before sending transactions.

## What already exists

- [x] Axum application, shared application state, and `/health` endpoint.
- [x] PostgreSQL, Valkey, and Soroban client construction.
- [x] HTTP tracing and centralized error responses.
- [x] Vault, lending, oracle, and liquidation module placeholders.
- [x] Initial wallet migration file; application to a database was not verified.
- [x] Backend architecture and ordered implementation plan.

These checks reflect source inspection, not a passing build or deployment test.

## P0 — Establish configuration and contract compatibility

Dependencies: none. Complete before transaction features.

- [ ] Record Testnet network passphrase, RPC provider, deployment epoch/start ledger, four deployed contract IDs, executable hashes and contract interface versions. Check against deployment artifacts and live RPC; do not assume local source is deployed.
- [ ] Verify vault/pool/oracle/engine cross-references, configured borrow token, asset decimals, oracle precision, pause state, and feed mappings.
- [ ] Replace the positional `CONTRACT_IDS` array with named settings: `VAULT_CONTRACT_ID`, `POOL_CONTRACT_ID`, `ORACLE_CONTRACT_ID`, `LIQUIDATION_CONTRACT_ID`.
- [ ] Add network identity to configuration and all database/cache namespaces. Validate addresses and reject incompatible deployments at startup/readiness.
- [ ] Standardize `VALKEY_URL`; temporarily accept `VALUEKEY_URL` with a deprecation message if existing environments require it.
- [ ] Bind `src/main.rs` to configured `PORT` and host. Add graceful shutdown.
- [ ] Add configurable request/RPC timeouts and CORS origins; avoid logging secrets through `Debug`.
- [ ] Add `.env.example` containing placeholders only and document startup. Keep real `.env` ignored.
- [ ] Add local PostgreSQL/Valkey development setup and an explicit migration command. Verify empty-database startup and migration failure reporting.
- [ ] Split liveness from dependency readiness, with bounded checks and a defined cache-degraded policy.

Done when: a fresh developer environment starts reproducibly, changing `PORT` works, and network/contract configuration errors are actionable.

## P1 — Build one complete read path

Dependencies: P0.

- [ ] Add a typed Soroban adapter and fixture-backed decoders using the verified contract specification. Prove the installed client supports simulation and XDR/result handling.
- [ ] Define amount strings, checked i128 conversion, decimals, basis points, ledger/time metadata, and debt-free health serialization.
- [ ] Implement `GET /api/v1/protocol` and a minimal asset registry with on-chain support/config verification.
- [ ] Implement `GET /api/v1/wallets/{address}/position`: collateral, debt, total credit limit, available headroom and health.
- [ ] Simulate debt getters without submitting them; report the ledger/time and distinguish an observed estimate from persisted state.
- [ ] Implement `GET /api/v1/markets` using real pool getters and `GET /api/v1/wallets/{address}/supply` using `get_user_supply`.
- [ ] Implement price reads with raw/normalized timestamps, precision, missing-price behavior, display staleness, and strict risk-read errors. Cover seconds/milliseconds paths explicitly.
- [ ] Add stable API error codes and request IDs; preserve upstream failure context internally without exposing sensitive diagnostics.
- [ ] Define DTOs/OpenAPI examples and pagination limits. Add short-lived caching only after reads are correct.
- [ ] Test large amounts above JavaScript safe-integer range, no collateral/debt, stale/missing prices, wrong network, RPC timeout, and known contract errors.

Done when: a real Testnet wallet response matches direct contract simulations, and unavailable risk data is never shown as zero debt or a healthy position.

## P2 — Database and durable transaction foundation

Dependencies: P0; can proceed alongside P1.

- [ ] Add a new migration to deduplicate/key the wallet table by network/address. Preserve data and define optional display-name behavior.
- [ ] Create contract/asset registry, transaction request, and scoped idempotency tables with constraints and indexes.
- [ ] Define a transaction state machine covering prepared, submitted/pending, confirmed success, confirmed failure, expired and unresolved outcomes.
- [ ] Store transaction intent, exact prepared body, network, source, expiry, payload fingerprint, and transaction hash when available. Set retention limits for XDR.
- [ ] Make request persistence and idempotency reservation atomic. Reject key reuse with a different payload.
- [ ] Add database integration checks for fresh migrations, upgrade from the existing wallet table, duplicate requests and concurrent workers.

Done when: an interrupted process can recover transaction tracking without generating a second spending intent.

## P3 — Wallet-signed transaction flow

Dependencies: P1 and P2.

- [ ] Implement `POST /api/v1/transactions/prepare` first for `deposit`; validate allowlisted action/contract, asset, amount, source and network.
- [ ] Simulate and assemble resources, fees, sequence, expiry and Soroban authorization requirements. Return unsigned XDR and a human-readable summary.
- [ ] Integrate one frontend wallet's authorization-entry and envelope signing flow. Handle any required re-simulation before the final envelope is signed.
- [ ] Implement `POST /api/v1/transactions/submit` with exact intent/body matching, bounded fees and sizes, permitted envelope types and duplicate handling.
- [ ] Add `GET /api/v1/transactions/{hash}` plus a worker that reconciles pending/ambiguous submissions from RPC results.
- [ ] Complete deposit end to end, then add `withdraw`, `supply`, `withdraw_liquidity`, `borrow`, and `repay` through the same pipeline.
- [ ] Invalidate relevant cached reads after confirmed settlement. Never update balances on HTTP acceptance alone.
- [ ] Handle wallet rejection, bad authorization, altered XDR, expired preparation, sequence collision, insufficient fees/balance, archived state, paused actions and simulation failures.
- [ ] Test a submission timeout followed by retry; verify it returns/reconciles the same hash without automatically rebuilding and resubmitting a new transaction.

Done when: a funded Testnet wallet can supply, deposit, borrow, repay, withdraw collateral and withdraw liquidity, with confirmed failures and unresolved outcomes displayed accurately.

## P4 — Event indexing and history

Dependencies: P1 and P2; integrate transaction confirmations from P3.

- [ ] Add `chain_events`, checkpoints, collateral/debt/supply/price projections and their indexes from the architecture.
- [ ] Build the separately runnable worker with per-stream ownership, bounded pagination, retry backoff and graceful shutdown.
- [ ] Capture actual event XDR fixtures and implement decoders for vault, pool, oracle and engine events; retain raw payload and decoder version.
- [ ] Commit raw events, decoded changes or durable refresh jobs, and checkpoints atomically; enforce unique network/event identity.
- [ ] Bootstrap from a verified deployment ledger. If complete history is unavailable, record the baseline and gaps explicitly.
- [ ] Seed and verify asset discovery from configuration plus asset events. Discover wallets from events and reconcile vault position pages of at most 64 entries.
- [ ] Handle position-index movement during pagination with reconciliation. Include supplier-only wallets, which are not discoverable from collateral positions alone.
- [ ] Periodically refresh debt, supplier balances, oracle prices and configuration; do not infer all current state from transaction events.
- [ ] Implement wallet activity with bounded cursor pagination and coverage/lag metadata.
- [ ] Alert on unknown event schemas, stale checkpoints, missing history and reconciliation mismatches. Replay after decoder updates.
- [ ] Test duplicate/out-of-order delivery, restart between ingestion and checkpoint commit, empty pages, RPC downtime, expired cursors and Testnet deployment resets.
- [ ] Document archival backfill and resnapshot procedures; never present a resnapshot as recovered historical activity.

Done when: restarting and replaying the worker produces no duplicate activity, projections reconcile with contract reads, and history gaps are visible.

## P5 — Frontend integration and Testnet release

Dependencies: P3 and P4.

- [ ] Publish the OpenAPI contract and wire the webapp to API reads, wallet signing, submission and status polling.
- [ ] Show pending versus confirmed actions, price age, data lag, borrow-headroom estimates, simulation errors and preparation expiry in the UI.
- [ ] Add bounded rate limits for reads, simulation and submission; configure explicit origins, body limits, ingress TLS and safe error handling.
- [ ] Containerize API/worker, add deployment configuration, and run migrations once before rolling out compatible application code.
- [ ] Add CI: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and database-backed integration checks with isolated services.
- [ ] Run opt-in Testnet integration tests with dedicated funded accounts; never require production credentials in ordinary CI.
- [ ] Monitor HTTP/RPC errors, index lag, pending transaction age, stale prices, worker failures and database health.
- [ ] Back up PostgreSQL and rehearse restoration plus checkpoint replay. Add runbooks for RPC outage, contract upgrade, schema mismatch, archived state and Testnet reset.
- [ ] Run the complete six-action flow and restart API/worker during a pending transaction. Confirm recovery and accurate frontend status.

Done when: the Testnet webapp completes the full lending lifecycle, recovers from worker/API restarts, and operators can identify stale or incomplete data.

## P6 — Follow-up features after the MVP

- [ ] Add liquidation candidate views with live engine eligibility checks and clearly timestamped results.
- [ ] Add user-signed liquidation preparation only after validating the actual `liquidate(liquidator, user, max_repay_amount)` interface and authorization tree.
- [ ] If an automated keeper is required, define separate signer custody, funding, spending limits, fresh simulation, deduplication, monitoring and an emergency stop.
- [ ] Add wallet challenge/session authentication only for private profiles/preferences; test expiry, replay protection, domain/network binding and supported account types.
- [ ] Add notifications, historical analytics or streaming updates only against a reliable indexed baseline.
- [ ] Assess multi-pool/multi-network support when required. Keep network/contract keys from the first migration to make expansion possible.
- [ ] Treat auctions, swaps, oracle publishing, RWA onboarding and redemption as separate requirements; do not invent endpoints from diagrams alone.
- [ ] Before any mainnet release, separately verify the deployed contract review status, operator controls, capacity, backup recovery and end-to-end compatibility.

## Start with these three tasks

1. Fix configuration and verify the deployed Testnet contract set (P0).
2. Deliver one accurate wallet-position endpoint through typed simulations (P1).
3. Build durable transaction records, then complete a wallet-signed deposit before extending to other actions (P2–P3).
