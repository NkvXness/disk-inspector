import { statusCards } from "../data/bootstrap";
import { StatusCard } from "./StatusCard";

export function AppShell() {
  return (
    <main className="app-shell">
      <section className="hero">
        <div>
          <p className="eyebrow">Disk Inspector</p>
          <h1>Find where your disk space is going.</h1>
          <p className="hero-copy">
            A desktop utility for scanning folders, summarizing disk usage, and
            turning heavy files into clear, reviewable reports.
          </p>
        </div>

        <div className="scan-panel" aria-label="Scan setup preview">
          <span className="panel-label">Day 1 bootstrap</span>
          <h2>Ready for scanner work</h2>
          <p>
            The app shell is in place. Folder selection, scan commands, and
            results will be added in the next development days.
          </p>
          <button type="button" disabled>
            Select folder
          </button>
        </div>
      </section>

      <section className="status-grid" aria-label="Project status">
        {statusCards.map((card) => (
          <StatusCard key={card.title} {...card} />
        ))}
      </section>
    </main>
  );
}
