import type { ResultPlaceholder } from "../data/dashboard";

type ResultsPreviewProps = {
  items: ResultPlaceholder[];
};

export function ResultsPreview({ items }: ResultsPreviewProps) {
  return (
    <section className="results-preview" aria-label="Results preview">
      <div className="section-heading">
        <span className="panel-label">Planned result areas</span>
        <h2>What the scanner will populate</h2>
      </div>

      <div className="result-list">
        {items.map((item) => (
          <article className="result-row" key={item.name}>
            <div>
              <strong>{item.name}</strong>
              <p>{item.detail}</p>
            </div>
            <span>{item.size}</span>
          </article>
        ))}
      </div>
    </section>
  );
}
