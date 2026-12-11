import { Link } from "@tanstack/react-router";
import { TASK_FILTERS, type TaskFilter } from "../types";

const LABELS: Readonly<Record<TaskFilter, string>> = { all: "All tasks", open: "To do", done: "Finished" };

type FilterTabsProps = { readonly active: TaskFilter };

export function FilterTabs({ active }: FilterTabsProps) {
  return (
    <nav className="tabs" aria-label="Filter tasks">
      {TASK_FILTERS.map((filter) => (
        <Link
          key={filter}
          to="/"
          search={{ show: filter }}
          className={filter === active ? "tab tab-active" : "tab"}
          aria-current={filter === active ? "page" : undefined}
        >
          {LABELS[filter]}
        </Link>
      ))}
    </nav>
  );
}
