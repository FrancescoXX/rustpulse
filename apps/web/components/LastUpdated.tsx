import { fmtDate } from "@/lib/format";

export default function LastUpdated({ at }: { at: string | null | undefined }) {
  return (
    <span className="text-xs text-slate-400">Updated {fmtDate(at)}</span>
  );
}
