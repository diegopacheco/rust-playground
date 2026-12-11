import { useState } from "react";
import { useForm } from "@tanstack/react-form";
import { FieldError } from "../../../components/FieldError";
import { ApiError } from "../../../http";
import { useCreateTask } from "../hooks";
import { blankToNull, notesError, titleError } from "../types";

export function NewTaskForm() {
  const create = useCreateTask();
  const [showNotes, setShowNotes] = useState(false);
  const form = useForm({
    defaultValues: { title: "", notes: "" },
    onSubmit: async ({ value, formApi }) => {
      await create.mutateAsync({ title: value.title.trim(), notes: blankToNull(value.notes) });
      formApi.reset();
      setShowNotes(false);
    },
  });
  const serverError = create.error instanceof ApiError ? create.error.firstError("title") : undefined;

  return (
    <form
      className="new-task"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit().catch(() => undefined);
      }}
    >
      <form.Field name="title" validators={{ onSubmit: ({ value }) => titleError(value) }}>
        {(field) => (
          <div className="new-task-row">
            <label className="sr-only" htmlFor="new-title">
              New task
            </label>
            <input
              id="new-title"
              placeholder="What needs doing?"
              value={field.state.value}
              onChange={(e) => field.handleChange(e.target.value)}
              onBlur={field.handleBlur}
            />
            <form.Subscribe selector={(s) => s.isSubmitting}>
              {(submitting) => (
                <button type="submit" className="btn btn-primary" disabled={submitting}>
                  {submitting ? "Adding..." : "Add task"}
                </button>
              )}
            </form.Subscribe>
            <FieldError message={field.state.meta.errors[0] ?? serverError} />
          </div>
        )}
      </form.Field>
      {showNotes ? (
        <form.Field name="notes" validators={{ onSubmit: ({ value }) => notesError(value) }}>
          {(field) => (
            <div>
              <label className="sr-only" htmlFor="new-notes">
                Notes
              </label>
              <textarea
                id="new-notes"
                placeholder="Notes (optional)"
                rows={3}
                value={field.state.value}
                onChange={(e) => field.handleChange(e.target.value)}
              />
              <FieldError message={field.state.meta.errors[0]} />
            </div>
          )}
        </form.Field>
      ) : (
        <button type="button" className="link-button" onClick={() => setShowNotes(true)}>
          + Add notes
        </button>
      )}
    </form>
  );
}
