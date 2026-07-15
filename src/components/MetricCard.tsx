import type { SummaryCard } from "../data/dashboard";

export function MetricCard({ label, value, detail }: SummaryCard) {
  return (
    <article className="metric-card">
      <span>{label}</span>
      <strong>{value}</strong>
      <p>{detail}</p>
    </article>
  );
}
