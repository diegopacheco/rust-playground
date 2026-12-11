import { createRootRoute, Link, Outlet } from "@tanstack/react-router";
import { ErrorPanel } from "../components/ErrorPanel";

export const Route = createRootRoute({
  component: RootLayout,
  errorComponent: ({ error }) => (
    <RootFrame>
      <ErrorPanel error={error instanceof Error ? error : new Error(String(error))} />
    </RootFrame>
  ),
  notFoundComponent: () => (
    <RootFrame>
      <p className="empty">This page does not exist.</p>
    </RootFrame>
  ),
});

function RootLayout() {
  return (
    <RootFrame>
      <Outlet />
    </RootFrame>
  );
}

function RootFrame({ children }: { readonly children: React.ReactNode }) {
  return (
    <div className="shell">
      <header className="masthead">
        <Link to="/" search={{ show: "all" }} className="brand">
          <span className="brand-mark">L</span>
          <span>
            Tasks <small>on Laravel Rust</small>
          </span>
        </Link>
      </header>
      <main>{children}</main>
      <footer className="foot">Rust 2024 + Laravel Rust 0.3 backend, React 19 + TanStack frontend</footer>
    </div>
  );
}
