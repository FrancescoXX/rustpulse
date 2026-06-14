// Small formatting helpers used across the dashboard.

const compact = new Intl.NumberFormat("en-US", {
  notation: "compact",
  maximumFractionDigits: 1,
});
const full = new Intl.NumberFormat("en-US");

/** 1_234_567 -> "1.2M" */
export function fmtCompact(n: number | null | undefined): string {
  if (n == null) return "—";
  return compact.format(n);
}

/** 1_234_567 -> "1,234,567" */
export function fmtFull(n: number | null | undefined): string {
  if (n == null) return "—";
  return full.format(n);
}

/** 0.42 -> "+42.0%" (signed). */
export function fmtPctSigned(fraction: number | null | undefined): string {
  if (fraction == null) return "—";
  const pct = fraction * 100;
  const sign = pct > 0 ? "+" : "";
  return `${sign}${pct.toFixed(1)}%`;
}

/** 0.94 -> "94%" (rate, 0..1). */
export function fmtRate(fraction: number | null | undefined): string {
  if (fraction == null) return "—";
  return `${Math.round(fraction * 100)}%`;
}

/** ISO timestamp -> "Jun 13, 2026". */
export function fmtDate(iso: string | null | undefined): string {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  return d.toLocaleDateString("en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

/** ISO timestamp -> "3 days ago" (coarse). */
export function fmtRelative(iso: string | null | undefined): string {
  if (!iso) return "—";
  const then = new Date(iso).getTime();
  if (Number.isNaN(then)) return "—";
  const diffMs = Date.now() - then;
  const day = 86_400_000;
  const days = Math.round(diffMs / day);
  if (days <= 0) return "today";
  if (days === 1) return "yesterday";
  if (days < 30) return `${days} days ago`;
  const months = Math.round(days / 30);
  if (months < 12) return `${months} mo ago`;
  const years = Math.round(months / 12);
  return `${years} yr ago`;
}

/** ms -> "4.9s" or "850ms". */
export function fmtLatency(ms: number | null | undefined): string {
  if (ms == null) return "—";
  if (ms >= 1000) return `${(ms / 1000).toFixed(1)}s`;
  return `${Math.round(ms)}ms`;
}

/** USD -> "$3.80". */
export function fmtUsd(n: number | null | undefined): string {
  if (n == null) return "—";
  return `$${n.toFixed(2)}`;
}
