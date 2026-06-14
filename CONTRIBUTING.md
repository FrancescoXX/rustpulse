# Contributing to RustPulse

Thanks for your interest! RustPulse is meant to be an easy project to extend.
The single most valuable contribution is **a live data provider** — the
architecture already has the seams.

## Ground rules

- Keep the UI clean and the copy grounded. No hype words ("revolutionary",
  "ultimate", "game-changing"). Prefer "public ecosystem signals".
- Every metric must show its source. Never imply a number is exact worldwide
  usage when it is a sample or a signal.
- Prefer line charts, small tables, and metric cards. No pie charts.

## Local development

```bash
cp .env.example .env
docker compose up --build
```

Or run the pieces directly:

```bash
# Backend (repo root)
cargo run -p rustpulse-worker -- migrate
cargo run -p rustpulse-worker -- seed
cargo run -p rustpulse-api

# Frontend (apps/web)
npm install && npm run dev
```

## Adding a live data provider

This is the main extension point. Each provider implements `DataSource` in
`crates/rustpulse-sources/`:

```rust
#[async_trait]
pub trait DataSource {
    fn name(&self) -> &'static str;
    async fn fetch(&self) -> Result<SourcePayload>;
    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()>;
}
```

To take a provider live:

1. Find the `TODO(live)` in its module (e.g. `crates_io.rs`, `github.rs`).
2. Implement `fetch` to call the real upstream (respect rate limits and any
   crawler policy; read tokens from the environment).
3. Leave `ingest` as-is — it already upserts idempotently.
4. Register the provider in `all_sources()` if it is new.

The worker then picks it up via `rustpulse-worker ingest <name>` and `seed`.

## Tests

```bash
cargo test          # backend unit + integration tests
```

- Pure logic (trending score, security status, AI scoring) is unit tested in
  `rustpulse-core` and `rustpulse-ai-bench`.
- API integration tests in `apps/api/tests/` run against a live `DATABASE_URL`
  and no-op when it is unset, so `cargo test` stays green anywhere.

Please add tests for new scoring/logic, and keep the API JSON snake_case.

## Code style

- Rust: `cargo fmt` and `cargo clippy` before pushing.
- TypeScript/React: match the existing component style; keep components small and
  presentational where possible.

## Pull requests

- Keep PRs focused. Describe what signal you added and where it comes from.
- Update the README data-sources table and roadmap if relevant.
