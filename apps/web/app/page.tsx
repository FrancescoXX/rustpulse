import Link from "next/link";
import { api, type CrateDetail } from "@/lib/api";
import { fmtCompact, fmtFull, fmtPctSigned } from "@/lib/format";
import MetricCard from "@/components/MetricCard";
import Section from "@/components/Section";
import TrendChart from "@/components/TrendChart";
import RepoTable from "@/components/RepoTable";
import AdvisoryTable from "@/components/AdvisoryTable";
import AdoptionSignalCard from "@/components/AdoptionSignalCard";
import AiLeaderboardTable from "@/components/AiLeaderboardTable";
import ErrorState from "@/components/ErrorState";

export const dynamic = "force-dynamic";

async function getData() {
  const [summary, trending, repos, security, adoption, ai] = await Promise.all([
    api.summary(),
    api.trending(),
    api.repos(),
    api.security(),
    api.adoption(),
    api.aiLeaderboard(),
  ]);

  let featured: CrateDetail | null = null;
  if (summary.fastest_growing_crate) {
    try {
      featured = await api.crate(summary.fastest_growing_crate);
    } catch {
      featured = null;
    }
  }
  return { summary, trending, repos, security, adoption, ai, featured };
}

export default async function HomePage() {
  let data;
  try {
    data = await getData();
  } catch {
    return (
      <div>
        <Hero />
        <div className="mt-8">
          <ErrorState />
        </div>
      </div>
    );
  }

  const { summary, trending, repos, security, adoption, ai, featured } = data;
  const chart =
    featured?.downloads_trend.map((p) => ({
      date: p.snapshot_date,
      value: p.downloads_30d,
    })) ?? [];

  return (
    <div>
      <Hero />

      {/* Metric cards */}
      <div className="mt-8 grid grid-cols-2 gap-4 md:grid-cols-3">
        <MetricCard
          label="Tracked crates"
          value={fmtFull(summary.total_crates)}
          sub="in this sample"
        />
        <MetricCard
          label="Downloads (30d)"
          value={fmtCompact(summary.downloads_30d)}
          sub="across tracked crates"
        />
        <MetricCard
          label="New releases (7d)"
          value={fmtFull(summary.new_crates_7d)}
          sub="crates with a fresh release"
        />
        <MetricCard
          label="Fastest growing"
          value={summary.fastest_growing_crate ?? "—"}
          sub="by 7-day download growth"
          accent
        />
        <MetricCard
          label="Open advisories"
          value={fmtFull(summary.open_advisories)}
          sub="unpatched, in this sample"
        />
        <MetricCard
          label="AI benchmark leader"
          value={summary.ai_benchmark_leader ?? "—"}
          sub="mocked — see /ai"
        />
      </div>

      {/* Download momentum chart */}
      {featured ? (
        <Section
          title="Download momentum"
          description={`30-day downloads for the fastest-growing tracked crate, ${featured.crate.name}.`}
          source="crates.io"
        >
          <TrendChart data={chart} valueLabel="Downloads (30d)" />
        </Section>
      ) : null}

      {/* Trending crates */}
      <Section
        title="Trending crates this week"
        description="Crates with at least 1,000 downloads in the last 7 days, ranked by growth."
        source="crates.io"
        action={
          <Link
            href="/crates"
            className="text-sm font-medium text-rust-700 hover:underline"
          >
            All crates →
          </Link>
        }
      >
        <div className="card overflow-x-auto">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
                <th className="px-4 py-3 font-medium">Crate</th>
                <th className="px-4 py-3 text-right font-medium">7-day downloads</th>
                <th className="px-4 py-3 text-right font-medium">Growth</th>
              </tr>
            </thead>
            <tbody>
              {trending.slice(0, 6).map((c) => (
                <tr
                  key={c.name}
                  className="border-b border-slate-100 last:border-0 hover:bg-slate-50"
                >
                  <td className="px-4 py-3">
                    <Link
                      href={`/crates/${c.name}`}
                      className="font-medium text-slate-900 hover:text-rust-700"
                    >
                      {c.name}
                    </Link>
                    <div className="max-w-sm truncate text-xs text-slate-400">
                      {c.description}
                    </div>
                  </td>
                  <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                    {fmtCompact(c.downloads_7d)}
                  </td>
                  <td className="px-4 py-3 text-right tabular-nums text-emerald-600">
                    {fmtPctSigned(c.growth_rate)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      {/* Top repositories */}
      <Section
        title="Top Rust repositories"
        description="Popular Rust projects on GitHub by stars."
        source="GitHub"
        action={
          <Link
            href="/repos"
            className="text-sm font-medium text-rust-700 hover:underline"
          >
            All repositories →
          </Link>
        }
      >
        <RepoTable repos={repos.slice(0, 8)} />
      </Section>

      {/* Security pulse */}
      <Section
        title="Rust security pulse"
        description={`${security.open_advisories} open and ${security.patched_advisories} patched advisories in this sample.`}
        source="RustSec"
        action={
          <Link
            href="/security"
            className="text-sm font-medium text-rust-700 hover:underline"
          >
            Security →
          </Link>
        }
      >
        <AdvisoryTable advisories={security.recent.slice(0, 5)} />
      </Section>

      {/* Adoption signals */}
      <Section
        title="Adoption signals"
        description="External public signals — surveys and rankings, not exact usage numbers."
        action={
          <Link
            href="/adoption"
            className="text-sm font-medium text-rust-700 hover:underline"
          >
            All signals →
          </Link>
        }
      >
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
          {adoption.slice(0, 4).map((s) => (
            <AdoptionSignalCard key={s.id} signal={s} />
          ))}
        </div>
      </Section>

      {/* AI benchmark preview */}
      <Section
        title="Can AI write Rust?"
        description="A preview of the AI Rust benchmark. The leaderboard below is mocked sample data."
        action={
          <Link
            href="/ai"
            className="text-sm font-medium text-rust-700 hover:underline"
          >
            Full benchmark →
          </Link>
        }
      >
        <AiLeaderboardTable rows={ai.leaderboard.slice(0, 3)} />
        <p className="mt-2 text-xs text-slate-400">
          Illustrative sample data — RustPulse does not yet run real benchmarks.
        </p>
      </Section>
    </div>
  );
}

function Hero() {
  return (
    <section className="py-6">
      <h1 className="text-4xl font-bold tracking-tight text-slate-900 sm:text-5xl">
        RustPulse
      </h1>
      <p className="mt-3 text-lg text-slate-600">
        The Rust ecosystem in one clean dashboard.
      </p>
      <p className="mt-3 max-w-2xl text-sm leading-relaxed text-slate-500">
        Public ecosystem signals from crates.io, GitHub, RustSec, and other
        sources. These numbers are signals, not a perfect measure of worldwide
        Rust usage.
      </p>
    </section>
  );
}
