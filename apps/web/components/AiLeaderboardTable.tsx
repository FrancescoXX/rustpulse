import type { AiLeaderboardRow } from "@/lib/api";
import { fmtDate, fmtLatency, fmtRate, fmtUsd } from "@/lib/format";

export default function AiLeaderboardTable({
  rows,
}: {
  rows: AiLeaderboardRow[];
}) {
  return (
    <div className="card overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
            <th className="px-4 py-3 font-medium">Model</th>
            <th className="px-4 py-3 font-medium">Provider</th>
            <th className="px-4 py-3 text-right font-medium">Compile</th>
            <th className="px-4 py-3 text-right font-medium">Tests</th>
            <th className="px-4 py-3 text-right font-medium">Hallucinated</th>
            <th className="px-4 py-3 text-right font-medium">Unsafe</th>
            <th className="px-4 py-3 text-right font-medium">Avg latency</th>
            <th className="px-4 py-3 text-right font-medium">Cost</th>
            <th className="px-4 py-3 font-medium">Last run</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr
              key={`${r.provider}-${r.model}`}
              className="border-b border-slate-100 last:border-0 hover:bg-slate-50"
            >
              <td className="px-4 py-3 font-medium text-slate-900">{r.model}</td>
              <td className="px-4 py-3 text-slate-600">{r.provider}</td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtRate(r.compile_success_rate)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtRate(r.test_pass_rate)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtRate(r.hallucinated_crate_rate)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtRate(r.unsafe_usage_rate)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtLatency(r.avg_latency_ms)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtUsd(r.cost_usd)}
              </td>
              <td className="px-4 py-3 text-slate-500">{fmtDate(r.last_run)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
