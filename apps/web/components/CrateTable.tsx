import Link from "next/link";
import clsx from "clsx";
import type { CrateListItem } from "@/lib/api";
import { fmtCompact, fmtDate, fmtPctSigned } from "@/lib/format";
import SecurityStatusBadge from "./SecurityStatusBadge";

export default function CrateTable({ items }: { items: CrateListItem[] }) {
  return (
    <div className="card overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-slate-200 text-left text-xs uppercase tracking-wide text-slate-500">
            <th className="px-4 py-3 font-medium">Crate</th>
            <th className="px-4 py-3 text-right font-medium">Downloads</th>
            <th className="px-4 py-3 text-right font-medium">7-day</th>
            <th className="px-4 py-3 text-right font-medium">Growth</th>
            <th className="px-4 py-3 font-medium">Last release</th>
            <th className="px-4 py-3 font-medium">Security</th>
          </tr>
        </thead>
        <tbody>
          {items.map((c) => (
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
                {fmtCompact(c.downloads_total)}
              </td>
              <td className="px-4 py-3 text-right tabular-nums text-slate-700">
                {fmtCompact(c.downloads_7d)}
              </td>
              <td
                className={clsx(
                  "px-4 py-3 text-right tabular-nums",
                  c.growth_rate >= 0 ? "text-emerald-600" : "text-red-600",
                )}
              >
                {fmtPctSigned(c.growth_rate)}
              </td>
              <td className="px-4 py-3 text-slate-500">
                {fmtDate(c.last_release)}
              </td>
              <td className="px-4 py-3">
                <SecurityStatusBadge status={c.security_status} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
