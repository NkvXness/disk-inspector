import { resultPlaceholders, summaryCards } from "../data/dashboard";
import { EmptyResults } from "./EmptyResults";
import { MetricCard } from "./MetricCard";
import { ResultsPreview } from "./ResultsPreview";

export function DashboardPage() {
  return (
    <main className="dashboard">
      <header className="dashboard-header">
        <div>
          <p className="eyebrow">Dashboard</p>
          <h1>Analyze disk usage without touching your files.</h1>
          <p>
            Choose a folder, run a read-only scan, and review the folders and
            files that use the most space.
          </p>
        </div>

        <div className="scan-actions" aria-label="Scan controls preview">
          <button type="button" className="primary-action" disabled>
            Select folder
          </button>
          <button type="button" className="secondary-action" disabled>
            Start scan
          </button>
        </div>
      </header>

      <section className="metric-grid" aria-label="Scan summary">
        {summaryCards.map((card) => (
          <MetricCard key={card.label} {...card} />
        ))}
      </section>

      <section className="workspace-grid">
        <EmptyResults />
        <ResultsPreview items={resultPlaceholders} />
      </section>
    </main>
  );
}
