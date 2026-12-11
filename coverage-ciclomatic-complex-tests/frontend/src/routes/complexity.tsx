import { createFileRoute, Link } from "@tanstack/react-router";
import { toProject } from "../features/reports/catalog";
import { ComplexityStatsView, ComplexityTable } from "../features/reports/components/ComplexityTable";
import { QueryView } from "../features/reports/components/QueryView";
import { useComplexity } from "../features/reports/hooks";
import { ProjectTabs } from "./-ProjectTabs";

export const Route = createFileRoute("/complexity")({
  validateSearch: (search: Record<string, unknown>) => ({ project: toProject(search.project) }),
  component: ComplexityPage,
});

function ComplexityPage() {
  const { project } = Route.useSearch();
  const query = useComplexity(project);
  return (
    <section className="page">
      <h2 className="page-title">Cyclomatic complexity</h2>
      <ProjectTabs current={project} link={(p, label) => <Link to="/complexity" search={{ project: p }}>{label}</Link>} />
      <QueryView query={query} rows={8}>
        {(report) => (
          <>
            <div className="card">
              <ComplexityStatsView stats={report.stats} />
            </div>
            <ComplexityTable functions={report.functions} stats={report.stats} />
          </>
        )}
      </QueryView>
    </section>
  );
}
