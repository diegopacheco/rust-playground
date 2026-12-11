import { createFileRoute, Link } from "@tanstack/react-router";
import { KIND_LABELS } from "../features/reports/catalog";
import { ProjectCard } from "../features/reports/components/ProjectCard";
import { QueryView } from "../features/reports/components/QueryView";
import { useSummary } from "../features/reports/hooks";

export const Route = createFileRoute("/")({ component: Overview });

function Overview() {
  const query = useSummary();
  return (
    <section className="page">
      <h2 className="page-title">Overview</h2>
      <QueryView query={query} rows={6}>
        {(projects) => (
          <div className="grid">
            {projects.map((p) => (
              <ProjectCard
                key={p.project}
                summary={p}
                renderKind={(kind) => (
                  <Link to="/tests" search={{ project: p.project, kind }}>
                    {KIND_LABELS[kind]}
                  </Link>
                )}
              />
            ))}
          </div>
        )}
      </QueryView>
    </section>
  );
}
