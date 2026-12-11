import { createFileRoute, Link } from "@tanstack/react-router";
import { toProject } from "../features/reports/catalog";
import { CoverageTable } from "../features/reports/components/CoverageTable";
import { MetricBar } from "../features/reports/components/MetricBar";
import { QueryView } from "../features/reports/components/QueryView";
import { BRANCH_GATE, LINE_GATE } from "../features/reports/format";
import { useCoverage } from "../features/reports/hooks";
import { ProjectTabs } from "./-ProjectTabs";

export const Route = createFileRoute("/coverage")({
  validateSearch: (search: Record<string, unknown>) => ({ project: toProject(search.project) }),
  component: CoveragePage,
});

function CoveragePage() {
  const { project } = Route.useSearch();
  const query = useCoverage(project);
  return (
    <section className="page">
      <h2 className="page-title">Line and branch coverage</h2>
      <ProjectTabs current={project} link={(p, label) => <Link to="/coverage" search={{ project: p }}>{label}</Link>} />
      <QueryView query={query} rows={8}>
        {(report) => (
          <>
            <div className="metrics card">
              <MetricBar label="Lines" metric={report.lines} gate={LINE_GATE} />
              <MetricBar label="Branches" metric={report.branches} gate={BRANCH_GATE} />
            </div>
            <CoverageTable files={report.files} />
          </>
        )}
      </QueryView>
    </section>
  );
}
