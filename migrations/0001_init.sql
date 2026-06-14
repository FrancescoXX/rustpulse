-- RustPulse initial schema.
--
-- One migration that creates every table the MVP needs. Run by the worker
-- via `sqlx::migrate!` (embedded at compile time). Idempotent re-seeding
-- relies on the UNIQUE constraints declared here.

CREATE TABLE IF NOT EXISTS data_sources (
    id              BIGSERIAL PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    url             TEXT NOT NULL,
    description     TEXT NOT NULL DEFAULT '',
    last_updated_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS crates (
    id              BIGSERIAL PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    description     TEXT NOT NULL DEFAULT '',
    repository      TEXT,
    homepage        TEXT,
    documentation   TEXT,
    downloads_total BIGINT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS crate_versions (
    id           BIGSERIAL PRIMARY KEY,
    crate_id     BIGINT NOT NULL REFERENCES crates(id) ON DELETE CASCADE,
    version      TEXT NOT NULL,
    published_at TIMESTAMPTZ,
    edition      TEXT,
    rust_version TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (crate_id, version)
);

CREATE TABLE IF NOT EXISTS crate_download_snapshots (
    id              BIGSERIAL PRIMARY KEY,
    crate_id        BIGINT NOT NULL REFERENCES crates(id) ON DELETE CASCADE,
    snapshot_date   DATE NOT NULL,
    downloads_total BIGINT NOT NULL DEFAULT 0,
    downloads_day   BIGINT NOT NULL DEFAULT 0,
    downloads_7d    BIGINT NOT NULL DEFAULT 0,
    downloads_30d   BIGINT NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (crate_id, snapshot_date)
);

CREATE TABLE IF NOT EXISTS github_repositories (
    id            BIGSERIAL PRIMARY KEY,
    owner         TEXT NOT NULL,
    name          TEXT NOT NULL,
    full_name     TEXT NOT NULL UNIQUE,
    description   TEXT NOT NULL DEFAULT '',
    url           TEXT NOT NULL,
    language      TEXT,
    stars         BIGINT NOT NULL DEFAULT 0,
    forks         BIGINT NOT NULL DEFAULT 0,
    open_issues   BIGINT NOT NULL DEFAULT 0,
    watchers      BIGINT NOT NULL DEFAULT 0,
    pushed_at     TIMESTAMPTZ,
    archived      BOOLEAN NOT NULL DEFAULT FALSE,
    snapshot_date DATE NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS rustsec_advisories (
    id          BIGSERIAL PRIMARY KEY,
    advisory_id TEXT NOT NULL UNIQUE,
    crate_name  TEXT NOT NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    date        DATE,
    -- Patched version range, or NULL if there is no fix (an "open" advisory).
    patched     TEXT,
    severity    TEXT,
    url         TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS adoption_signals (
    id           BIGSERIAL PRIMARY KEY,
    source       TEXT NOT NULL,
    metric_name  TEXT NOT NULL,
    metric_value DOUBLE PRECISION,
    metric_label TEXT,
    date         DATE,
    url          TEXT,
    notes        TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (source, metric_name)
);

CREATE TABLE IF NOT EXISTS ai_benchmark_runs (
    id                      BIGSERIAL PRIMARY KEY,
    model                   TEXT NOT NULL,
    provider                TEXT NOT NULL,
    benchmark_name          TEXT NOT NULL,
    started_at              TIMESTAMPTZ,
    completed_at            TIMESTAMPTZ,
    total_tasks             INTEGER NOT NULL DEFAULT 0,
    compile_success_rate    DOUBLE PRECISION,
    test_pass_rate          DOUBLE PRECISION,
    hallucinated_crate_rate DOUBLE PRECISION,
    cost_usd                DOUBLE PRECISION,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (model, benchmark_name)
);

CREATE TABLE IF NOT EXISTS ai_benchmark_results (
    id                  BIGSERIAL PRIMARY KEY,
    run_id              BIGINT NOT NULL REFERENCES ai_benchmark_runs(id) ON DELETE CASCADE,
    task_name           TEXT NOT NULL,
    task_category       TEXT NOT NULL,
    passed_compile      BOOLEAN NOT NULL DEFAULT FALSE,
    passed_tests        BOOLEAN NOT NULL DEFAULT FALSE,
    hallucinated_crates INTEGER NOT NULL DEFAULT 0,
    used_unsafe         BOOLEAN NOT NULL DEFAULT FALSE,
    latency_ms          BIGINT,
    tokens_input        BIGINT,
    tokens_output       BIGINT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_download_snapshots_crate_date
    ON crate_download_snapshots (crate_id, snapshot_date DESC);
CREATE INDEX IF NOT EXISTS idx_crate_versions_crate
    ON crate_versions (crate_id);
CREATE INDEX IF NOT EXISTS idx_github_repos_stars
    ON github_repositories (stars DESC);
CREATE INDEX IF NOT EXISTS idx_rustsec_crate
    ON rustsec_advisories (crate_name);
CREATE INDEX IF NOT EXISTS idx_ai_results_run
    ON ai_benchmark_results (run_id);
