import type { ReactNode } from "react";
import { BRANCH_GATE, formatSeconds, LINE_GATE, testVerdict } from "../format";
import { PROJECT_LABELS } from "../labels";
import type { KindSummary, ProjectSummary, TestKind } from "../types";
import { ComplexityStatsView } from "./ComplexityTable";
import { MetricBar } from "./MetricBar";
import { Pill } from "./Pill";

type Props = { readonly summary: ProjectSummary; readonly renderKind: (kind: TestKind) => ReactNode };

function KindRow({ kind, renderKind }: { readonly kind: KindSummary; readonly renderKind: (kind: TestKind) => ReactNode }) {
  const verdict = testVerdict(kind.totals);
  const t = kind.totals;
  return (
    <tr>
      <th scope="row">{renderKind(kind.kind)}</th>
      <td>
        <Pill tone={verdict.tone}>{verdict.label}</Pill>
      </td>
      <td>{t?.total ?? "-"}</td>
      <td>{t?.passed ?? "-"}</td>
      <td>{t?.failed ?? "-"}</td>
      <td>{t?.skipped ?? "-"}</td>
      <td>{t ? formatSeconds(t.seconds) : "-"}</td>
    </tr>
  );
}

export function ProjectCard({ summary, renderKind }: Props) {
  const titleId = `${summary.project}-title`;
  return (
    <article className="card" aria-labelledby={titleId}>
      <h2 id={titleId}>{PROJECT_LABELS[summary.project]}</h2>
      <h3>Coverage</h3>
      {summary.coverage ? (
        <div className="metrics">
          <MetricBar label="Lines" metric={summary.coverage.lines} gate={LINE_GATE} />
          <MetricBar label="Branches" metric={summary.coverage.branches} gate={BRANCH_GATE} />
        </div>
      ) : (
        <p className="empty">No coverage report yet. Run ./scripts/coverage-test.sh</p>
      )}
      <h3>Cyclomatic complexity</h3>
      {summary.complexity ? (
        <ComplexityStatsView stats={summary.complexity} />
      ) : (
        <p className="empty">No complexity report yet. Run ./scripts/complexity-test.sh</p>
      )}
      <h3>Tests by type</h3>
      <table className="kinds" aria-label={`${PROJECT_LABELS[summary.project]} tests by type`}>
        <thead>
          <tr>
            <th scope="col">Type</th>
            <th scope="col">Result</th>
            <th scope="col">Total</th>
            <th scope="col">Passed</th>
            <th scope="col">Failed</th>
            <th scope="col">Skipped</th>
            <th scope="col">Time</th>
          </tr>
        </thead>
        <tbody>
          {summary.tests.map((kind) => (
            <KindRow key={kind.kind} kind={kind} renderKind={renderKind} />
          ))}
        </tbody>
      </table>
    </article>
  );
}
