const ROWS = [0, 1, 2] as const;

export function TaskSkeleton() {
  return (
    <ul className="skeleton" aria-label="Loading tasks">
      {ROWS.map((row) => (
        <li key={row} className="skeleton-row">
          <span className="skeleton-box skeleton-check" />
          <span className="skeleton-box skeleton-title" />
          <span className="skeleton-box skeleton-date" />
        </li>
      ))}
    </ul>
  );
}
