import { createFileRoute, Link } from "@tanstack/react-router";
import { KIND_LABELS, KINDS_BY_PROJECT, toKind, toProject } from "../features/reports/catalog";
import { QueryView } from "../features/reports/components/QueryView";
import { TestRunView } from "../features/reports/components/TestRunView";
import { useTestRun } from "../features/reports/hooks";
import { ProjectTabs } from "./-ProjectTabs";

export const Route = createFileRoute("/tests")({
  validateSearch: (search: Record<string, unknown>) => {
    const project = toProject(search.project);
    return { project, kind: toKind(project, search.kind) };
  },
  component: TestsPage,
});

function TestsPage() {
  const { project, kind } = Route.useSearch();
  const query = useTestRun(project, kind);
  return (
    <section className="page">
      <h2 className="page-title">Test reports by type</h2>
      <ProjectTabs current={project} link={(p, label) => <Link to="/tests" search={{ project: p, kind: "unit" }}>{label}</Link>} />
      <nav aria-label="Test type" className="tabs">
        {KINDS_BY_PROJECT[project].map((k) => (
          <span key={k} className={k === kind ? "tab tab-active" : "tab"}>
            <Link to="/tests" search={{ project, kind: k }}>
              {KIND_LABELS[k]}
            </Link>
          </span>
        ))}
      </nav>
      <QueryView query={query} rows={10}>
        {(run) => <TestRunView run={run} />}
      </QueryView>
    </section>
  );
}
