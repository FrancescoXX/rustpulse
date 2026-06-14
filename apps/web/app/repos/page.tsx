import { api } from "@/lib/api";
import PageHeader from "@/components/PageHeader";
import RepoTable from "@/components/RepoTable";
import EmptyState from "@/components/EmptyState";
import ErrorState from "@/components/ErrorState";
import SourceBadge from "@/components/SourceBadge";

export const dynamic = "force-dynamic";

export default async function ReposPage() {
  let repos;
  try {
    repos = await api.repos();
  } catch {
    return (
      <div>
        <PageHeader
          title="Repositories"
          subtitle="Popular Rust projects on GitHub."
        />
        <ErrorState />
      </div>
    );
  }

  return (
    <div>
      <PageHeader
        title="Repositories"
        subtitle="Popular Rust projects on GitHub, by stars. Stars and activity are public signals of interest, not usage."
      />
      <div className="mb-4 flex justify-end">
        <SourceBadge source="GitHub" />
      </div>
      {repos.length === 0 ? (
        <EmptyState message="No repositories to show yet." />
      ) : (
        <RepoTable repos={repos} />
      )}
    </div>
  );
}
