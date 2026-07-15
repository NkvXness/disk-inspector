export function EmptyResults() {
  return (
    <section className="empty-results" aria-label="Empty scan results">
      <span className="panel-label">No scan yet</span>
      <h2>Your scan results will appear here.</h2>
      <p>
        Day 3 defines the layout only. Folder picking, scan commands, and real
        results are planned for later milestones.
      </p>
      <div className="empty-state-rows" aria-hidden="true">
        <span />
        <span />
        <span />
      </div>
    </section>
  );
}
