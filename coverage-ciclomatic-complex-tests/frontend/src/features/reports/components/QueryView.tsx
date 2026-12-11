import type { UseQueryResult } from "@tanstack/react-query";
import type { ReactNode } from "react";

export function Skeleton({ rows }: { readonly rows: number }) {
  return (
    <div role="status" aria-label="Loading" className="skeleton-list">
      {Array.from({ length: rows }, (_, i) => (
        <div key={i} className="skeleton" />
      ))}
    </div>
  );
}

export function ErrorPanel({ error, onRetry }: { readonly error: Error; readonly onRetry: () => void }) {
  return (
    <div role="alert" className="error-panel">
      <p>{error.message}</p>
      <button type="button" onClick={onRetry}>
        Try again
      </button>
    </div>
  );
}

type Props<T> = {
  readonly query: UseQueryResult<T, Error>;
  readonly rows?: number;
  readonly children: (data: T) => ReactNode;
};

export function QueryView<T>({ query, rows = 4, children }: Props<T>) {
  if (query.isPending) return <Skeleton rows={rows} />;
  if (query.isError) return <ErrorPanel error={query.error} onRetry={() => void query.refetch()} />;
  return <>{children(query.data)}</>;
}
