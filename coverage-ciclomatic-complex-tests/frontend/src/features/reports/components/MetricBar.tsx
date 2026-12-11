import { coverageTone, formatPercent, type Tone } from "../format";
import type { Metric } from "../types";
import { Pill } from "./Pill";

type Props = { readonly label: string; readonly metric: Metric; readonly gate: number };

function verdictText(tone: Tone, gate: number): string {
  if (tone === "none") return "nothing to measure";
  return tone === "pass" ? `meets ${gate}% gate` : `below ${gate}% gate`;
}

export function MetricBar({ label, metric, gate }: Props) {
  const tone = coverageTone(metric, gate);
  const width = metric.percent ?? 0;
  return (
    <div className="metric">
      <div className="metric-head">
        <span>{label}</span>
        <strong>{formatPercent(metric)}</strong>
      </div>
      <div className="bar" role="meter" aria-label={`${label} coverage`} aria-valuenow={width} aria-valuemin={0} aria-valuemax={100}>
        <div className={`fill fill-${tone}`} style={{ width: `${width}%` }} />
        <div className="gate-mark" style={{ left: `${gate}%` }} />
      </div>
      <div className="metric-foot">
        <span>
          {metric.covered} of {metric.total} covered
        </span>
        <Pill tone={tone}>{verdictText(tone, gate)}</Pill>
      </div>
    </div>
  );
}
