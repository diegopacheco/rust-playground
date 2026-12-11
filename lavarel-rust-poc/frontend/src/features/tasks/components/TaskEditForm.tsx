import { useForm } from "@tanstack/react-form";
import { useNavigate } from "@tanstack/react-router";
import { ErrorPanel } from "../../../components/ErrorPanel";
import { FieldError } from "../../../components/FieldError";
import { ApiError } from "../../../http";
import { useDeleteTask, useUpdateTask } from "../hooks";
import { blankToNull, notesError, titleError, type Task } from "../types";

type TaskEditFormProps = { readonly task: Task };

export function TaskEditForm({ task }: TaskEditFormProps) {
  const update = useUpdateTask(task.id);
  const remove = useDeleteTask();
  const navigate = useNavigate();
  const form = useForm({
    defaultValues: { title: task.title, notes: task.notes ?? "", done: task.done },
    onSubmit: async ({ value }) => {
      await update.mutateAsync({ title: value.title.trim(), notes: blankToNull(value.notes), done: value.done });
    },
  });
  const serverError = update.error instanceof ApiError ? update.error.firstError("title") : undefined;

  const onDelete = async () => {
    await remove.mutateAsync(task.id);
    await navigate({ to: "/", search: { show: "all" } });
  };

  return (
    <form
      className="edit-task"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit().catch(() => undefined);
      }}
    >
      <form.Field name="title" validators={{ onChange: ({ value }) => titleError(value) }}>
        {(field) => (
          <label className="field">
            <span>Title</span>
            <input value={field.state.value} onChange={(e) => field.handleChange(e.target.value)} />
            <FieldError message={field.state.meta.errors[0] ?? serverError} />
          </label>
        )}
      </form.Field>
      <form.Field name="notes" validators={{ onChange: ({ value }) => notesError(value) }}>
        {(field) => (
          <label className="field">
            <span>Notes</span>
            <textarea rows={5} value={field.state.value} onChange={(e) => field.handleChange(e.target.value)} />
            <FieldError message={field.state.meta.errors[0]} />
          </label>
        )}
      </form.Field>
      <form.Field name="done">
        {(field) => (
          <label className="field-inline">
            <input type="checkbox" className="check" checked={field.state.value} onChange={(e) => field.handleChange(e.target.checked)} />
            <span>Finished</span>
          </label>
        )}
      </form.Field>
      {update.isSuccess && !update.isPending ? <p className="saved">Saved.</p> : null}
      {remove.error ? <ErrorPanel error={remove.error} title="Could not delete the task" /> : null}
      <div className="actions">
        <form.Subscribe selector={(s) => [s.canSubmit, s.isSubmitting] as const}>
          {([canSubmit, submitting]) => (
            <button type="submit" className="btn btn-primary" disabled={!canSubmit || submitting}>
              {submitting ? "Saving..." : "Save changes"}
            </button>
          )}
        </form.Subscribe>
        <button type="button" className="btn btn-danger" disabled={remove.isPending} onClick={() => void onDelete().catch(() => undefined)}>
          {remove.isPending ? "Deleting..." : "Delete task"}
        </button>
      </div>
    </form>
  );
}
