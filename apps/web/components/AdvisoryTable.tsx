import clsx from "clsx";
import type { RustsecAdvisory } from "@/lib/api";
import { fmtDate } from "@/lib/format";

function severityClass(severity: string | null): string {
  switch ((severity ?? "").toLowerCase()) {
    case "critical":
      return "bg-red-100 text-red-800";
    case "high":
      return "bg-red-50 text-red-700";
    case "medium":
      return "bg-amber-50 text-amber-700";
    case "low":
      return "bg-slate-100 text-slate-600";
    default:
      return "bg-slate-100 text-slate-500";
  }
}

export default function AdvisoryTable({
  advisories,
}: {
  advisories: RustsecAdvisory[];
}) {
  return (
    <div className="card overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
            <th className="px-4 py-3 font-medium">Advisory</th>
            <th className="px-4 py-3 font-medium">Crate</th>
            <th className="px-4 py-3 font-medium">Severity</th>
            <th className="px-4 py-3 font-medium">Status</th>
            <th className="px-4 py-3 font-medium">Date</th>
          </tr>
        </thead>
        <tbody>
          {advisories.map((a) => {
            const open = a.patched === null;
            return (
              <tr
                key={a.advisory_id}
                className="border-b border-slate-100 last:border-0 hover:bg-slate-50"
              >
                <td className="px-4 py-3">
                  {a.url ? (
                    <a
                      href={a.url}
                      target="_blank"
                      rel="noreferrer"
                      className="font-mono text-xs font-medium text-slate-900 hover:text-rust-700"
                    >
                      {a.advisory_id}
                    </a>
                  ) : (
                    <span className="font-mono text-xs">{a.advisory_id}</span>
                  )}
                  <div className="max-w-md truncate text-xs text-slate-400">
                    {a.title}
                  </div>
                </td>
                <td className="px-4 py-3 font-mono text-xs text-slate-700">
                  {a.crate_name}
                </td>
                <td className="px-4 py-3">
                  <span
                    className={clsx(
                      "inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium capitalize",
                      severityClass(a.severity),
                    )}
                  >
                    {a.severity ?? "—"}
                  </span>
                </td>
                <td className="px-4 py-3">
                  {open ? (
                    <span className="text-xs font-medium text-red-700">Open</span>
                  ) : (
                    <span className="text-xs text-emerald-700">
                      Patched {a.patched}
                    </span>
                  )}
                </td>
                <td className="px-4 py-3 text-slate-500">{fmtDate(a.date)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
