import PageHeader from "@/components/PageHeader";

const SOURCES = [
  ["crates.io", "Crate metadata, versions, and download counts."],
  ["GitHub", "Stars, forks, issues, and activity for Rust repositories."],
  ["RustSec", "Security advisories for Rust crates."],
  ["Stack Overflow / Stack Exchange", "Developer survey and tag-activity signals."],
  ["Public surveys & rankings", "TIOBE, RedMonk, the State of Rust survey, and similar."],
  ["AI Rust benchmarks", "A future benchmark of AI code generation for Rust (mocked today)."],
];

export default function AboutPage() {
  return (
    <div className="max-w-2xl">
      <PageHeader
        title="About RustPulse"
        subtitle="The Rust ecosystem in one clean dashboard."
      />

      <div className="space-y-4 text-slate-700">
        <p>
          RustPulse tracks <strong>public signals</strong> from the Rust
          ecosystem. It does not claim to measure exact global Rust usage —
          that is not something anyone can measure precisely. Instead, it
          collects public data and presents it clearly.
        </p>
        <p>The signals come from:</p>
        <ul className="space-y-2">
          {SOURCES.map(([name, desc]) => (
            <li key={name} className="card card-pad">
              <div className="font-medium text-slate-900">{name}</div>
              <div className="text-sm text-slate-500">{desc}</div>
            </li>
          ))}
        </ul>
        <p>
          The goal is to make the Rust ecosystem easier to understand at a
          glance — credible, grounded, and honest about what the numbers do and
          do not mean.
        </p>
        <div className="card card-pad bg-slate-50 text-sm text-slate-600">
          Every metric shows its source and, where relevant, when it was last
          updated. Numbers labelled as samples or placeholders are exactly that.
        </div>
        <p className="text-sm text-slate-500">
          RustPulse is open source. Contributions — especially live data
          providers — are welcome on{" "}
          <a
            href="https://github.com/rustpulse/rustpulse"
            target="_blank"
            rel="noreferrer"
            className="font-medium text-rust-700 hover:underline"
          >
            GitHub
          </a>
          .
        </p>
      </div>
    </div>
  );
}
