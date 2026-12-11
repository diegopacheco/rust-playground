import { createRootRoute, Link, Outlet } from "@tanstack/react-router";
import { ErrorPanel } from "../features/reports/components/QueryView";

export const Route = createRootRoute({
  component: RootLayout,
  errorComponent: ({ error, reset }) => <ErrorPanel error={error instanceof Error ? error : new Error(String(error))} onRetry={reset} />,
});

function RootLayout() {
  return (
    <div className="shell">
      <header className="top">
        <div className="brand">
          <span className="logo" aria-hidden="true">
            PH
          </span>
          <div>
            <h1>ParcelHub Quality</h1>
            <p>Coverage, cyclomatic complexity and test results from the last run</p>
          </div>
        </div>
        <nav aria-label="Main" className="main-nav">
          <Link to="/" activeOptions={{ exact: true }}>
            Overview
          </Link>
          <Link to="/coverage" search={{ project: "backend" }} activeOptions={{ includeSearch: false }}>
            Coverage
          </Link>
          <Link to="/complexity" search={{ project: "backend" }} activeOptions={{ includeSearch: false }}>
            Complexity
          </Link>
          <Link to="/tests" search={{ project: "backend", kind: "unit" }} activeOptions={{ includeSearch: false }}>
            Test reports
          </Link>
        </nav>
      </header>
      <main>
        <Outlet />
      </main>
    </div>
  );
}
