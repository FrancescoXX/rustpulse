import { api } from "@/lib/api";
import PageHeader from "@/components/PageHeader";
import AdoptionSignalCard from "@/components/AdoptionSignalCard";
import EmptyState from "@/components/EmptyState";
import ErrorState from "@/components/ErrorState";

export const dynamic = "force-dynamic";

export default async function AdoptionPage() {
  let signals;
  try {
    signals = await api.adoption();
  } catch {
    return (
      <div>
        <PageHeader
          title="Adoption signals"
          subtitle="External public signals about Rust adoption."
        />
        <ErrorState />
      </div>
    );
  }

  return (
    <div>
      <PageHeader
        title="Adoption signals"
        subtitle="External public signals — developer surveys and language rankings. These are sentiment and interest signals, not exact usage numbers."
      />
      {signals.length === 0 ? (
        <EmptyState message="No adoption signals yet." />
      ) : (
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {signals.map((s) => (
            <AdoptionSignalCard key={s.id} signal={s} />
          ))}
        </div>
      )}
    </div>
  );
}
