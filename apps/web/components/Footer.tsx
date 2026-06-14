import Link from "next/link";

const SOURCES = [
  { label: "crates.io", href: "https://crates.io" },
  { label: "GitHub", href: "https://github.com/topics/rust" },
  { label: "RustSec", href: "https://rustsec.org" },
  { label: "Stack Overflow", href: "https://survey.stackoverflow.co" },
];

export default function Footer() {
  return (
    <footer className="mt-16 border-t border-slate-200 bg-white">
      <div className="mx-auto max-w-6xl px-4 py-10 text-sm text-slate-500">
        <div className="flex flex-col gap-6 sm:flex-row sm:justify-between">
          <div className="max-w-md">
            <div className="flex items-center gap-2 text-slate-900">
              <span className="inline-block h-2.5 w-2.5 rounded-full bg-rust-500" />
              <span className="font-semibold">RustPulse</span>
            </div>
            <p className="mt-2">
              Public ecosystem signals for the Rust programming language. These
              numbers are signals, not a perfect measure of worldwide Rust
              usage.
            </p>
          </div>
          <div className="flex gap-10">
            <div>
              <div className="mb-2 font-medium text-slate-700">Data sources</div>
              <ul className="space-y-1">
                {SOURCES.map((s) => (
                  <li key={s.label}>
                    <a
                      href={s.href}
                      className="hover:text-rust-700"
                      target="_blank"
                      rel="noreferrer"
                    >
                      {s.label}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
            <div>
              <div className="mb-2 font-medium text-slate-700">Project</div>
              <ul className="space-y-1">
                <li>
                  <a
                    href="https://github.com/rustpulse/rustpulse"
                    className="hover:text-rust-700"
                    target="_blank"
                    rel="noreferrer"
                  >
                    GitHub
                  </a>
                </li>
                <li>
                  <Link href="/about" className="hover:text-rust-700">
                    About
                  </Link>
                </li>
              </ul>
            </div>
          </div>
        </div>
        <p className="mt-8 text-xs text-slate-400">
          Open source · Built with Rust, Axum, and Next.js
        </p>
      </div>
    </footer>
  );
}
