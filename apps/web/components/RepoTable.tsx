import type { GithubRepository } from "@/lib/api";
import { fmtCompact, fmtRelative } from "@/lib/format";

export default function RepoTable({ repos }: { repos: GithubRepository[] }) {
  return (
    <div className="card overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
            <th className="px-4 py-3 font-medium">Repository</th>
            <th className="px-4 py-3 text-right font-medium">Stars</th>
            <th className="px-4 py-3 text-right font-medium">Forks</th>
            <th className="px-4 py-3 text-right font-medium">Open issues</th>
            <th className="px-4 py-3 font-medium">Last push</th>
          </tr>
        </thead>
        <tbody>
          {repos.map((r) => (
            <tr
              key={r.full_name}
              className="border-b border-slate-100 last:border-0 hover:bg-slate-50"
            >
              <td className="px-4 py-3">
                <a
                  href={r.url}
                  target="_blank"
                  rel="noreferrer"
                  className="font-medium text-slate-900 hover:text-rust-700"
                >
                  {r.full_name}
                </a>
                <div className="max-w-md truncate text-xs text-slate-400">
                  {r.description}
                </div>
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtCompact(r.stars)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtCompact(r.forks)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtCompact(r.open_issues)}
              </td>
              <td className="px-4 py-3 text-slate-500">
                {fmtRelative(r.pushed_at)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
