import clsx from "clsx";
import type { SecurityStatus } from "@/lib/api";

const STYLES: Record<SecurityStatus, { label: string; className: string }> = {
  ok: { label: "OK", className: "bg-emerald-50 text-emerald-700" },
  advisory: { label: "Advisory", className: "bg-red-50 text-red-700" },
  stale: { label: "Stale", className: "bg-amber-50 text-amber-700" },
  archived_repo: { label: "Archived repo", className: "bg-slate-100 text-slate-600" },
  unknown: { label: "Unknown", className: "bg-slate-100 text-slate-500" },
};

export default function SecurityStatusBadge({
  status,
}: {
  status: SecurityStatus;
}) {
  const s = STYLES[status] ?? STYLES.unknown;
  return (
    <span
      className={clsx(
        "inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium",
        s.className,
      )}
    >
      {s.label}
    </span>
  );
}
