import Link from "next/link";
import clsx from "clsx";
import { api } from "@/lib/api";
import PageHeader from "@/components/PageHeader";
import CrateTable from "@/components/CrateTable";
import EmptyState from "@/components/EmptyState";
import ErrorState from "@/components/ErrorState";
import SourceBadge from "@/components/SourceBadge";

export const dynamic = "force-dynamic";

const SORTS = [
  { key: "downloads_total", label: "Total downloads" },
  { key: "downloads_7d", label: "7-day" },
  { key: "growth", label: "Growth" },
  { key: "name", label: "Name" },
];

type SP = {
  q?: string;
  sort?: string;
  order?: string;
  page?: string;
};

export default async function CratesPage({
  searchParams,
}: {
  searchParams: SP;
}) {
  const q = searchParams.q ?? "";
  const sort = searchParams.sort ?? "downloads_total";
  const order = searchParams.order === "asc" ? "asc" : "desc";
  const page = Math.max(1, parseInt(searchParams.page ?? "1", 10) || 1);
  const perPage = 25;

  const query = `?page=${page}&per_page=${perPage}&sort=${sort}&order=${order}${
    q ? `&q=${encodeURIComponent(q)}` : ""
  }`;

  let data;
  try {
    data = await api.crates(query);
  } catch {
    return (
      <div>
        <PageHeader
          title="Crates"
          subtitle="Crate download and release signals from crates.io."
        />
        <ErrorState />
      </div>
    );
  }

  const totalPages = Math.max(1, Math.ceil(data.total / data.per_page));
  const sortHref = (key: string) =>
    `/crates?sort=${key}&order=desc${q ? `&q=${encodeURIComponent(q)}` : ""}`;
  const pageHref = (p: number) =>
    `/crates?sort=${sort}&order=${order}&page=${p}${
      q ? `&q=${encodeURIComponent(q)}` : ""
    }`;

  return (
    <div>
      <PageHeader
        title="Crates"
        subtitle="Crate download and release signals from crates.io. These are public signals, not exact usage."
      />

      <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
        <form action="/crates" method="get" className="flex items-center gap-2">
          <input
            type="text"
            name="q"
            defaultValue={q}
            placeholder="Search crates…"
            className="w-56 rounded-md border border-slate-300 px-3 py-1.5 text-sm outline-none focus:border-rust-400 focus:ring-1 focus:ring-rust-400"
          />
          <input type="hidden" name="sort" value={sort} />
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-3 py-1.5 text-sm font-medium text-white hover:bg-slate-700"
          >
            Search
          </button>
        </form>
        <SourceBadge source="crates.io" />
      </div>

      <div className="mb-4 flex flex-wrap items-center gap-2 text-sm">
        <span className="text-slate-500">Sort by:</span>
        {SORTS.map((s) => (
          <Link
            key={s.key}
            href={sortHref(s.key)}
            className={clsx(
              "rounded-md px-2.5 py-1",
              sort === s.key
                ? "bg-rust-50 font-medium text-rust-700"
                : "text-slate-600 hover:bg-slate-100",
            )}
          >
            {s.label}
          </Link>
        ))}
      </div>

      {data.items.length === 0 ? (
        <EmptyState message="No crates match your search." />
      ) : (
        <>
          <CrateTable items={data.items} />
          <div className="mt-4 flex items-center justify-between text-sm text-slate-500">
            <span>
              {data.total} crate{data.total === 1 ? "" : "s"} · page {page} of{" "}
              {totalPages}
            </span>
            <div className="flex gap-2">
              {page > 1 ? (
                <Link
                  href={pageHref(page - 1)}
                  className="rounded-md border border-slate-300 px-3 py-1 hover:bg-slate-100"
                >
                  Previous
                </Link>
              ) : null}
              {page < totalPages ? (
                <Link
                  href={pageHref(page + 1)}
                  className="rounded-md border border-slate-300 px-3 py-1 hover:bg-slate-100"
                >
                  Next
                </Link>
              ) : null}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
