# RustPulse

**The Rust ecosystem in one clean dashboard.**

RustPulse tracks public signals about the Rust programming language ecosystem —
from crates.io, GitHub, RustSec, developer surveys, and (soon) AI code-generation
benchmarks — and presents them in a single, calm, credible dashboard.

> These numbers are **public ecosystem signals**, not a perfect measure of
> worldwide Rust usage. RustPulse is honest about what the data can and cannot
> tell you.

<img width="1428" height="1190" alt="image" src="https://github.com/user-attachments/assets/090206ea-f972-43eb-ac6d-74f304faaa78" />




---

## What is RustPulse?

A small, polished, open-source dashboard that answers "how is the Rust ecosystem
doing?" at a glance:

- **Crates** — downloads, growth, releases, and a simple trending ranking.
- **Repositories** — popular Rust projects on GitHub by stars and activity.
- **Security** — RustSec advisories, open vs patched.
- **Adoption** — external public signals (surveys, language rankings).
- **AI** — a placeholder benchmark for "can AI actually write Rust?" (mocked today).

Every metric shows its **source** and, where relevant, when it was **last updated**.

## Why this exists

Rust's momentum is discussed everywhere, but the signals are scattered across a
dozen sites. RustPulse pulls the most important public signals into one place,
with a deliberate bias toward **credibility over hype**: no vanity metrics, no
pie charts, no claims of measuring "global usage".

## Features

- Clean, light, responsive UI with a single Rust-orange accent.
- REST API with consistent snake_case JSON and clear errors.
- Deterministic, unit-tested trending score and security-status logic.
- Modular data-source providers — swap sample data for live data by changing one
  method.
- Seeded sample data so the app is useful the moment it boots.
- Runs locally with a single `docker compose up`.

## Data sources

| Source | Signals |
|---|---|
| crates.io | Crate metadata, versions, download counts |
| GitHub | Stars, forks, issues, activity for top Rust repos |
| RustSec | Security advisories (open / patched) |
| Stack Overflow / Stack Exchange | Developer-survey and tag-activity signals |
| Public surveys & rankings | TIOBE, RedMonk, State of Rust survey |
| AI Rust benchmarks | Mocked leaderboard (placeholder) |

For the MVP every provider reads a committed sample fixture. The architecture is
built so going live means changing each provider's `fetch` method — look for
`TODO(live)` markers.

## Architecture

```
rustpulse/
  apps/
    api/      Rust + Axum HTTP API (lib + bin)
    worker/   Ingestion CLI: migrate / seed / ingest
    web/      Next.js + TypeScript + Tailwind dashboard
  crates/
    rustpulse-core/     Domain types, scoring + security logic (unit tested)
    rustpulse-sources/  DataSource providers (crates.io, GitHub, RustSec, …)
    rustpulse-ai-bench/ AI benchmark scaffold + mocked leaderboard
  migrations/   SQL schema (embedded via sqlx::migrate!)
  docker-compose.yml
```

- **Backend** — Rust, Axum, Tokio, SQLx (runtime queries — no DB needed at build
  time), serde, reqwest, tracing. PostgreSQL for storage.
- **Frontend** — Next.js (App Router), TypeScript, Tailwind CSS, Recharts. Pages
  fetch the API **server-side** over the private network, so there is no CORS
  dependency for the dashboard itself.
- **Data flow** — providers `fetch` a payload and `ingest` it with idempotent
  upserts; the API reads from Postgres and shapes JSON DTOs; the web app renders.

### Live demo (Zerops)

This repository is also deployed on [Zerops](https://zerops.io):

- Dashboard: https://webstage-2622-3000.prg1.zerops.app
- API: https://appstage-2622-8080.prg1.zerops.app

(Demo URLs may change; run it locally with the steps below.)

---

## Local setup

Requires Docker and Docker Compose.

```bash
cp .env.example .env
docker compose up --build
```

Then open:

- Frontend: <http://localhost:3000>
- Backend API: <http://localhost:8080>
- Database: `localhost:5432`

On startup the `worker` service runs migrations and seeds sample data, then the
API and web app come up. No API keys are required.

## Environment variables

See `.env.example`. None are required for the MVP.

| Variable | Purpose |
|---|---|
| `DATABASE_URL` | Postgres connection string |
| `API_BASE_URL` | Where the web app reaches the API (server-side) |
| `GITHUB_TOKEN` | Optional — raises the GitHub API rate limit (live mode) |
| `OPENAI_API_KEY` / `ANTHROPIC_API_KEY` / `GOOGLE_API_KEY` | Optional — future AI benchmarks |

## Backend commands

Run from the repository root (a Cargo workspace):

```bash
cargo build                                # build everything
cargo test                                 # run unit + integration tests
cargo run -p rustpulse-api                 # run the API (needs DATABASE_URL)
cargo run -p rustpulse-worker -- migrate   # apply migrations
cargo run -p rustpulse-worker -- seed      # load all sample data
cargo run -p rustpulse-worker -- ingest github   # run one provider
```

## Frontend commands

Run from `apps/web/`:

```bash
npm install
npm run dev     # http://localhost:3000 (set API_BASE_URL)
npm run build
npm run start
```

## Database migrations

Migrations live in `migrations/` as plain SQL and are embedded into the worker
binary at compile time via `sqlx::migrate!`. Apply them with:

```bash
cargo run -p rustpulse-worker -- migrate
```

## How to seed sample data

```bash
cargo run -p rustpulse-worker -- seed
```

This runs every provider's `fetch` + `ingest` (idempotent upserts) and seeds the
mocked AI leaderboard. Edit the JSON fixtures in
`crates/rustpulse-sources/data/` to change the sample data.

## API endpoints

| Method | Path | Returns |
|---|---|---|
| GET | `/api/health` | Liveness + DB ping |
| GET | `/api/summary` | Homepage metrics |
| GET | `/api/crates` | Paginated crates (sort / filter / search) |
| GET | `/api/crates/:name` | Crate detail (trend, versions, repo, advisories) |
| GET | `/api/crates/trending` | Trending crates by growth |
| GET | `/api/repos` | Top Rust GitHub repositories |
| GET | `/api/security` | RustSec advisory summary |
| GET | `/api/adoption` | Adoption signals |
| GET | `/api/ai/leaderboard` | Mocked AI benchmark leaderboard |
| GET | `/api/sources` | Data sources + last-updated timestamps |

## Roadmap

- [ ] Live crates.io ingestion (daily dump or API, polite rate limiting).
- [ ] Live GitHub ingestion behind `GITHUB_TOKEN`.
- [ ] Pull the RustSec advisory database (git) instead of the fixture.
- [ ] Scheduled ingestion (cron-style worker).
- [ ] Real AI Rust benchmark: generate → `cargo check`/`cargo test` → score.
- [ ] Per-crate history beyond the synthesized sample window.
- [ ] Optional caching / rate limiting on the API.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The most valuable contributions are
**live data providers** — the seams are already in place.

## License

[MIT](LICENSE).

## Disclaimer

RustPulse shows **public ecosystem signals**. It does not claim to measure exact
worldwide Rust usage — that is not something anyone can measure precisely.
Numbers labelled as samples or placeholders are exactly that.
