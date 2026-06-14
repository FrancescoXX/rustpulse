import Link from "next/link";
import { notFound } from "next/navigation";
import { api } from "@/lib/api";
import { fmtCompact, fmtDate } from "@/lib/format";
import TrendChart from "@/components/TrendChart";
import AdvisoryTable from "@/components/AdvisoryTable";
import SecurityStatusBadge from "@/components/SecurityStatusBadge";
import SourceBadge from "@/components/SourceBadge";

export const dynamic = "force-dynamic";

export default async function CrateDetailPage({
  params,
}: {
  params: { name: string };
}) {
  let detail;
  try {
    detail = await api.crate(params.name);
  } catch (e) {
    if (String(e).includes("404")) notFound();
    throw e;
  }

  const { crate, downloads_trend, versions, github_repo, advisories } = detail;
  const chart = downloads_trend.map((p) => ({
    date: p.snapshot_date,
    value: p.downloads_7d,
  }));

  return (
    <div>
      <div className="mb-2">
        <Link href="/crates" className="text-sm text-slate-500 hover:text-rust-700">
          ← All crates
        </Link>
      </div>

      <div className="flex flex-wrap items-center gap-3">
        <h1 className="text-3xl font-semibold tracking-tight text-slate-900">
          {crate.name}
        </h1>
        <SecurityStatusBadge status={detail.security_status} />
      </div>
      <p className="mt-2 max-w-2xl text-slate-600">{crate.description}</p>

      <div className="mt-4 flex flex-wrap gap-4 text-sm">
        {crate.repository ? (
          <a
            href={crate.repository}
            target="_blank"
            rel="noreferrer"
            className="text-rust-700 hover:underline"
          >
            Repository
          </a>
        ) : null}
        {crate.documentation ? (
          <a
            href={crate.documentation}
            target="_blank"
            rel="noreferrer"
            className="text-rust-700 hover:underline"
          >
            Documentation
          </a>
        ) : null}
        {crate.homepage ? (
          <a
            href={crate.homepage}
            target="_blank"
            rel="noreferrer"
            className="text-rust-700 hover:underline"
          >
            Homepage
          </a>
        ) : null}
        <a
          href={`https://crates.io/crates/${crate.name}`}
          target="_blank"
          rel="noreferrer"
          className="text-rust-700 hover:underline"
        >
          crates.io
        </a>
      </div>

      <div className="mt-6 grid grid-cols-2 gap-4 sm:grid-cols-4">
        <Stat label="Total downloads" value={fmtCompact(crate.downloads_total)} />
        <Stat
          label="Latest version"
          value={versions[0]?.version ?? "—"}
        />
        <Stat label="Versions tracked" value={String(versions.length)} />
        <Stat label="Advisories" value={String(advisories.length)} />
      </div>

      <div className="mb-3 mt-10 flex items-center justify-between">
        <h2 className="text-lg font-semibold tracking-tight text-slate-900">
          7-day downloads
        </h2>
        <SourceBadge source="crates.io" />
      </div>
      <TrendChart data={chart} valueLabel="7-day downloads" />

      <h2 className="mb-3 mt-10 text-lg font-semibold tracking-tight text-slate-900">
        Recent versions
      </h2>
      <div className="card overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
              <th className="px-4 py-3 font-medium">Version</th>
              <th className="px-4 py-3 font-medium">Published</th>
              <th className="px-4 py-3 font-medium">Edition</th>
              <th className="px-4 py-3 font-medium">Rust version</th>
            </tr>
          </thead>
          <tbody>
            {versions.map((v) => (
              <tr
                key={v.id}
                className="border-b border-slate-100 last:border-0 hover:bg-slate-50"
              >
                <td className="px-4 py-3 font-mono text-xs text-slate-900">
                  {v.version}
                </td>
                <td className="px-4 py-3 text-slate-500">
                  {fmtDate(v.published_at)}
                </td>
                <td className="px-4 py-3 text-slate-500">{v.edition ?? "—"}</td>
                <td className="px-4 py-3 text-slate-500">
                  {v.rust_version ?? "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {github_repo ? (
        <>
          <h2 className="mb-3 mt-10 text-lg font-semibold tracking-tight text-slate-900">
            Linked GitHub repository
          </h2>
          <div className="card card-pad">
            <a
              href={github_repo.url}
              target="_blank"
              rel="noreferrer"
              className="font-medium text-slate-900 hover:text-rust-700"
            >
              {github_repo.full_name}
            </a>
            <div className="mt-2 flex flex-wrap gap-6 text-sm text-slate-600">
              <span>{fmtCompact(github_repo.stars)} stars</span>
              <span>{fmtCompact(github_repo.forks)} forks</span>
              <span>{fmtCompact(github_repo.open_issues)} open issues</span>
              {github_repo.archived ? (
                <span className="text-amber-700">Archived</span>
              ) : null}
            </div>
          </div>
        </>
      ) : null}

      {advisories.length > 0 ? (
        <>
          <h2 className="mb-3 mt-10 text-lg font-semibold tracking-tight text-slate-900">
            Security advisories
          </h2>
          <AdvisoryTable advisories={advisories} />
        </>
      ) : null}
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="card card-pad">
      <div className="text-xs font-medium uppercase tracking-wide text-slate-500">
        {label}
      </div>
      <div className="mt-1 text-xl font-semibold text-slate-900">{value}</div>
    </div>
  );
}
