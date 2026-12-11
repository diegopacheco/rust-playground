import { Link } from "@tanstack/react-router";
import { createColumnHelper, tableFeatures, useTable } from "@tanstack/react-table";
import { ErrorPanel } from "../../../components/ErrorPanel";
import { useLastToggleError, useToggleTask } from "../hooks";
import type { Task, TaskFilter } from "../types";

const features = tableFeatures({});
const helper = createColumnHelper<typeof features, Task>();

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

const EMPTY: Readonly<Record<TaskFilter, string>> = {
  all: "No tasks yet. Add your first one above.",
  open: "Nothing left to do.",
  done: "No finished tasks yet.",
};

function DoneToggle({ task }: { readonly task: Task }) {
  const toggle = useToggleTask();
  return (
    <input
      type="checkbox"
      className="check"
      checked={task.done}
      aria-label={task.done ? `Mark "${task.title}" as to do` : `Mark "${task.title}" as finished`}
      onChange={() => toggle.mutate(task)}
    />
  );
}

const columns = helper.columns([
  helper.display({ id: "done", header: "Done", cell: ({ row }) => <DoneToggle task={row.original} /> }),
  helper.accessor("title", {
    header: "Task",
    cell: ({ row }) => (
      <Link to="/tasks/$taskId" params={{ taskId: row.original.id }} className={row.original.done ? "task-title task-done" : "task-title"}>
        {row.original.title}
      </Link>
    ),
  }),
  helper.accessor("createdAt", { header: "Created", cell: ({ getValue }) => dateFormat.format(new Date(getValue())) }),
]);

type TaskTableProps = { readonly tasks: Task[]; readonly filter: TaskFilter };

export function TaskTable({ tasks, filter }: TaskTableProps) {
  const table = useTable({ features, columns, data: tasks });
  const toggleError = useLastToggleError();

  if (tasks.length === 0) return <p className="empty">{EMPTY[filter]}</p>;

  return (
    <>
      {toggleError ? <ErrorPanel error={toggleError} title="Could not update the task, change was undone" /> : null}
      <table className="tasks">
        <thead>
          {table.getHeaderGroups().map((group) => (
            <tr key={group.id}>
              {group.headers.map((header) => (
                <th key={header.id} className={`col-${header.id}`}>
                  {header.isPlaceholder ? null : <table.FlexRender header={header} />}
                </th>
              ))}
            </tr>
          ))}
        </thead>
        <tbody>
          {table.getRowModel().rows.map((row) => (
            <tr key={row.id}>
              {row.getAllCells().map((cell) => (
                <td key={cell.id} className={`col-${cell.column.id}`}>
                  <table.FlexRender cell={cell} />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}
