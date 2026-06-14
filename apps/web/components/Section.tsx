import type { ReactNode } from "react";
import SourceBadge from "./SourceBadge";
import LastUpdated from "./LastUpdated";

export default function Section({
  title,
  description,
  source,
  updatedAt,
  action,
  children,
}: {
  title: string;
  description?: string;
  source?: string;
  updatedAt?: string | null;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="mt-12">
      <div className="mb-4 flex flex-wrap items-end justify-between gap-2">
        <div>
          <h2 className="text-lg font-semibold tracking-tight text-slate-900">
            {title}
          </h2>
          {description ? (
            <p className="mt-1 text-sm text-slate-500">{description}</p>
          ) : null}
        </div>
        <div className="flex items-center gap-3">
          {source ? <SourceBadge source={source} /> : null}
          {updatedAt !== undefined ? <LastUpdated at={updatedAt} /> : null}
          {action}
        </div>
      </div>
      {children}
    </section>
  );
}
