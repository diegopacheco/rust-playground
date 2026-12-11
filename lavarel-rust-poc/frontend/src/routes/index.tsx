import { createFileRoute } from "@tanstack/react-router";
import { ErrorPanel } from "../components/ErrorPanel";
import { FilterTabs } from "../features/tasks/components/FilterTabs";
import { NewTaskForm } from "../features/tasks/components/NewTaskForm";
import { TaskSkeleton } from "../features/tasks/components/TaskSkeleton";
import { TaskTable } from "../features/tasks/components/TaskTable";
import { useTasks } from "../features/tasks/hooks";
import { parseFilter, type TaskFilter } from "../features/tasks/types";

export const Route = createFileRoute("/")({
  validateSearch: (search: Record<string, unknown>): { show: TaskFilter } => ({ show: parseFilter(search.show) }),
  component: TasksPage,
});

function TasksPage() {
  const { show } = Route.useSearch();
  const tasks = useTasks(show);

  return (
    <section>
      <h1>Your tasks</h1>
      <NewTaskForm />
      <FilterTabs active={show} />
      {tasks.isPending ? <TaskSkeleton /> : null}
      {tasks.isError ? <ErrorPanel error={tasks.error} title="Could not load tasks" /> : null}
      {tasks.isSuccess ? <TaskTable tasks={tasks.data} filter={show} /> : null}
    </section>
  );
}
