import { api } from "@/lib/api";
import { fmtFull } from "@/lib/format";
import PageHeader from "@/components/PageHeader";
import MetricCard from "@/components/MetricCard";
import Section from "@/components/Section";
import AdvisoryTable from "@/components/AdvisoryTable";
import EmptyState from "@/components/EmptyState";
import ErrorState from "@/components/ErrorState";

export const dynamic = "force-dynamic";

export default async function SecurityPage() {
  let summary;
  try {
    summary = await api.security();
  } catch {
    return (
      <div>
        <PageHeader
          title="Security"
          subtitle="RustSec advisories for Rust crates."
        />
        <ErrorState />
      </div>
    );
  }

  return (
    <div>
      <PageHeader
        title="Security"
        subtitle="Security advisories for Rust crates, from the RustSec advisory database. A sample, not a complete index."
      />

      <div className="grid grid-cols-3 gap-4">
        <MetricCard
          label="Total advisories"
          value={fmtFull(summary.total_advisories)}
        />
        <MetricCard
          label="Open"
          value={fmtFull(summary.open_advisories)}
          sub="no fix available"
          accent
        />
        <MetricCard
          label="Patched"
          value={fmtFull(summary.patched_advisories)}
          sub="fix available"
        />
      </div>

      <Section title="Recent advisories" source="RustSec">
        {summary.recent.length === 0 ? (
          <EmptyState message="No advisories to show." />
        ) : (
          <AdvisoryTable advisories={summary.recent} />
        )}
      </Section>
    </div>
  );
}
