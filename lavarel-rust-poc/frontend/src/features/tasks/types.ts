import { ApiError } from "../../http";

export const TITLE_MAX = 120;
export const NOTES_MAX = 1000;

export type TaskId = number;

export type Task = {
  readonly id: TaskId;
  readonly title: string;
  readonly notes: string | null;
  readonly done: boolean;
  readonly createdAt: string;
};

export type NewTask = { readonly title: string; readonly notes: string | null };

export type TaskPatch = Partial<{ readonly title: string; readonly notes: string | null; readonly done: boolean }>;

export const TASK_FILTERS = ["all", "open", "done"] as const;
export type TaskFilter = (typeof TASK_FILTERS)[number];

export function parseFilter(raw: unknown): TaskFilter {
  return TASK_FILTERS.find((f) => f === raw) ?? "all";
}

export function filterQuery(filter: TaskFilter): string {
  switch (filter) {
    case "all":
      return "";
    case "open":
      return "?done=false";
    case "done":
      return "?done=true";
    default: {
      const unreachable: never = filter;
      return unreachable;
    }
  }
}

export function parseTaskId(raw: string): TaskId {
  const id = Number(raw);
  if (!Number.isInteger(id) || id <= 0) throw new ApiError(404, `task ${raw} not found`);
  return id;
}

export function parseTask(raw: unknown): Task {
  if (
    typeof raw === "object" &&
    raw !== null &&
    "id" in raw &&
    typeof raw.id === "number" &&
    "title" in raw &&
    typeof raw.title === "string" &&
    "done" in raw &&
    typeof raw.done === "boolean" &&
    "notes" in raw &&
    (raw.notes === null || typeof raw.notes === "string") &&
    "created_at" in raw &&
    typeof raw.created_at === "string"
  ) {
    return { id: raw.id, title: raw.title, notes: raw.notes, done: raw.done, createdAt: raw.created_at };
  }
  throw new ApiError(502, "invalid task payload");
}

export function parseTasks(raw: unknown): Task[] {
  if (!Array.isArray(raw)) throw new ApiError(502, "invalid task list payload");
  return raw.map(parseTask);
}

export function titleError(title: string): string | undefined {
  const trimmed = title.trim();
  if (trimmed.length === 0) return "Title is required";
  if (trimmed.length > TITLE_MAX) return `Title must be at most ${TITLE_MAX} characters`;
  return undefined;
}

export function notesError(notes: string): string | undefined {
  return notes.length > NOTES_MAX ? `Notes must be at most ${NOTES_MAX} characters` : undefined;
}

export function blankToNull(value: string): string | null {
  const trimmed = value.trim();
  return trimmed.length === 0 ? null : trimmed;
}
