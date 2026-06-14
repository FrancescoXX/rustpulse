// Typed client for the RustPulse API.
//
// All calls run server-side (from React Server Components) against the
// internal API URL, so no CORS is involved and the browser never talks to the
// API directly. The base URL is configured per environment via API_BASE_URL.

const API_BASE = process.env.API_BASE_URL ?? "http://localhost:8080";

// --- API types (mirror the Rust DTOs) ---------------------------------------

export type SecurityStatus =
  | "ok"
  | "advisory"
  | "stale"
  | "archived_repo"
  | "unknown";

export interface Summary {
  total_crates: number;
  downloads_30d: number;
  new_crates_7d: number;
  fastest_growing_crate: string | null;
  open_advisories: number;
  ai_benchmark_leader: string | null;
  last_updated_at: string | null;
}

export interface CrateListItem {
  name: string;
  description: string;
  downloads_total: number;
  downloads_7d: number;
  downloads_30d: number;
  growth_rate: number;
  last_release: string | null;
  repository: string | null;
  has_advisory: boolean;
  security_status: SecurityStatus;
}

export interface CratesPage {
  items: CrateListItem[];
  page: number;
  per_page: number;
  total: number;
}

export interface DownloadPoint {
  snapshot_date: string;
  downloads_total: number;
  downloads_day: number;
  downloads_7d: number;
  downloads_30d: number;
}

export interface CrateVersion {
  id: number;
  crate_id: number;
  version: string;
  published_at: string | null;
  edition: string | null;
  rust_version: string | null;
  created_at: string;
}

export interface GithubRepository {
  id: number;
  owner: string;
  name: string;
  full_name: string;
  description: string;
  url: string;
  language: string | null;
  stars: number;
  forks: number;
  open_issues: number;
  watchers: number;
  pushed_at: string | null;
  archived: boolean;
  snapshot_date: string;
  created_at: string;
}

export interface RustsecAdvisory {
  id: number;
  advisory_id: string;
  crate_name: string;
  title: string;
  description: string;
  date: string | null;
  patched: string | null;
  severity: string | null;
  url: string | null;
  created_at: string;
}

export interface Crate {
  id: number;
  name: string;
  description: string;
  repository: string | null;
  homepage: string | null;
  documentation: string | null;
  downloads_total: number;
  created_at: string;
  updated_at: string;
  last_seen_at: string;
}

export interface CrateDetail {
  crate: Crate;
  downloads_trend: DownloadPoint[];
  versions: CrateVersion[];
  github_repo: GithubRepository | null;
  advisories: RustsecAdvisory[];
  security_status: SecurityStatus;
}

export interface TrendingCrate {
  name: string;
  description: string;
  downloads_7d: number;
  previous_downloads_7d: number;
  downloads_30d: number;
  growth_score: number;
  growth_rate: number;
  repository: string | null;
}

export interface SecuritySummary {
  total_advisories: number;
  open_advisories: number;
  patched_advisories: number;
  recent: RustsecAdvisory[];
}

export interface AdoptionSignal {
  id: number;
  source: string;
  metric_name: string;
  metric_value: number | null;
  metric_label: string | null;
  date: string | null;
  url: string | null;
  notes: string | null;
  created_at: string;
}

export interface AiLeaderboardRow {
  model: string;
  provider: string;
  benchmark_name: string;
  compile_success_rate: number | null;
  test_pass_rate: number | null;
  hallucinated_crate_rate: number | null;
  unsafe_usage_rate: number | null;
  avg_latency_ms: number | null;
  cost_usd: number | null;
  last_run: string | null;
}

export interface AiLeaderboard {
  leaderboard: AiLeaderboardRow[];
  categories: string[];
  is_mocked: boolean;
}

export interface DataSource {
  id: number;
  name: string;
  url: string;
  description: string;
  last_updated_at: string | null;
  created_at: string;
}

// --- Fetch helper -----------------------------------------------------------

async function getJson<T>(path: string, revalidateSeconds = 300): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    next: { revalidate: revalidateSeconds },
    headers: { accept: "application/json" },
  });
  if (!res.ok) {
    throw new Error(`API request to ${path} failed with ${res.status}`);
  }
  return (await res.json()) as T;
}

export const api = {
  summary: () => getJson<Summary>("/api/summary"),
  crates: (query = "") => getJson<CratesPage>(`/api/crates${query}`),
  crate: (name: string) =>
    getJson<CrateDetail>(`/api/crates/${encodeURIComponent(name)}`),
  trending: () => getJson<TrendingCrate[]>("/api/crates/trending"),
  repos: () => getJson<GithubRepository[]>("/api/repos"),
  security: () => getJson<SecuritySummary>("/api/security"),
  adoption: () => getJson<AdoptionSignal[]>("/api/adoption"),
  aiLeaderboard: () => getJson<AiLeaderboard>("/api/ai/leaderboard"),
  sources: () => getJson<DataSource[]>("/api/sources"),
};
