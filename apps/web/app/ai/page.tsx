import { api } from "@/lib/api";
import PageHeader from "@/components/PageHeader";
import Section from "@/components/Section";
import AiLeaderboardTable from "@/components/AiLeaderboardTable";
import ErrorState from "@/components/ErrorState";

export const dynamic = "force-dynamic";

const METHODOLOGY = [
  "Ask a model to generate Rust code for a task.",
  "Write the generated code into a temporary Cargo project.",
  "Run cargo check to see whether it compiles.",
  "Run cargo test to see whether it passes.",
  "Detect hallucinated crates by checking dependencies against crates.io.",
  "Score the model across all tasks.",
];

export default async function AiPage() {
  let leaderboard;
  try {
    leaderboard = await api.aiLeaderboard();
  } catch {
    return (
      <div>
        <PageHeader
          title="Can AI actually write Rust?"
          subtitle="Benchmarking how well AI models generate, fix, and reason about Rust code."
        />
        <ErrorState />
      </div>
    );
  }

  return (
    <div>
      <PageHeader
        title="Can AI actually write Rust?"
        subtitle="This section will benchmark how well AI models generate, fix, and reason about Rust code — focusing on whether the code actually compiles, passes tests, and uses real crates."
      />

      <div className="card card-pad border-amber-200 bg-amber-50 text-sm text-amber-800">
        <div className="font-medium">Placeholder — sample data</div>
        <p className="mt-1 text-amber-700">
          The leaderboard below is illustrative sample data. RustPulse does not
          yet run real model benchmarks. The columns and categories show what it
          will measure.
        </p>
      </div>

      <Section title="Leaderboard">
        <AiLeaderboardTable rows={leaderboard.leaderboard} />
      </Section>

      <Section
        title="Benchmark categories"
        description="The kinds of task the benchmark will cover."
      >
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {leaderboard.categories.map((c) => (
            <div key={c} className="card card-pad text-sm text-slate-700">
              {c}
            </div>
          ))}
        </div>
      </Section>

      <Section
        title="How it will work"
        description="The planned benchmark pipeline — runnable Rust, not just plausible-looking text."
      >
        <ol className="card card-pad space-y-2 text-sm text-slate-700">
          {METHODOLOGY.map((step, i) => (
            <li key={i} className="flex gap-3">
              <span className="font-mono text-xs text-rust-600">
                {String(i + 1).padStart(2, "0")}
              </span>
              <span>{step}</span>
            </li>
          ))}
        </ol>
      </Section>
    </div>
  );
}
