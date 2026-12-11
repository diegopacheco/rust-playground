import { createFileRoute, Link } from "@tanstack/react-router";
import { ErrorPanel } from "../../components/ErrorPanel";
import { TaskEditForm } from "../../features/tasks/components/TaskEditForm";
import { TaskSkeleton } from "../../features/tasks/components/TaskSkeleton";
import { useTask } from "../../features/tasks/hooks";
import { parseTaskId } from "../../features/tasks/types";

export const Route = createFileRoute("/tasks/$taskId")({
  params: {
    parse: (params) => ({ taskId: parseTaskId(params.taskId) }),
    stringify: ({ taskId }) => ({ taskId: String(taskId) }),
  },
  component: TaskPage,
});

function TaskPage() {
  const { taskId } = Route.useParams();
  const task = useTask(taskId);

  return (
    <section>
      <Link to="/" search={{ show: "all" }} className="back">
        Back to all tasks
      </Link>
      <h1>Edit task #{taskId}</h1>
      {task.isPending ? <TaskSkeleton /> : null}
      {task.isError ? <ErrorPanel error={task.error} title="Could not load this task" /> : null}
      {task.isSuccess ? <TaskEditForm key={task.data.id} task={task.data} /> : null}
    </section>
  );
}
