import type { AdoptionSignal } from "@/lib/api";
import { fmtDate } from "@/lib/format";

function fmtValue(v: number | null): string {
  if (v == null) return "—";
  return Number.isInteger(v) ? String(v) : v.toFixed(1);
}

export default function AdoptionSignalCard({
  signal,
}: {
  signal: AdoptionSignal;
}) {
  return (
    <div className="card card-pad flex flex-col">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs font-medium uppercase tracking-wide text-slate-500">
          {signal.source}
        </span>
        <span className="text-xs text-slate-400">{fmtDate(signal.date)}</span>
      </div>
      <div className="mt-3 text-3xl font-semibold tracking-tight text-slate-900">
        {fmtValue(signal.metric_value)}
      </div>
      <div className="mt-1 text-sm font-medium text-slate-700">
        {signal.metric_name}
      </div>
      {signal.metric_label ? (
        <div className="mt-0.5 text-xs text-slate-500">{signal.metric_label}</div>
      ) : null}
      {signal.notes ? (
        <p className="mt-3 text-xs leading-relaxed text-slate-500">
          {signal.notes}
        </p>
      ) : null}
      {signal.url ? (
        <a
          href={signal.url}
          target="_blank"
          rel="noreferrer"
          className="mt-3 text-xs font-medium text-rust-700 hover:underline"
        >
          View source →
        </a>
      ) : null}
    </div>
  );
}
