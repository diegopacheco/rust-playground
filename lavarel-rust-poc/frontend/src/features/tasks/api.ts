import { http, type Http } from "../../http";
import { filterQuery, parseTask, parseTasks, type NewTask, type TaskFilter, type TaskId, type TaskPatch } from "./types";

export function createTasksApi(client: Http) {
  return {
    list: (filter: TaskFilter) => client.get(`/tasks${filterQuery(filter)}`, parseTasks),
    get: (id: TaskId) => client.get(`/tasks/${id}`, parseTask),
    create: (input: NewTask) => client.post("/tasks", input, parseTask),
    update: (id: TaskId, patch: TaskPatch) => client.patch(`/tasks/${id}`, patch, parseTask),
    remove: (id: TaskId) => client.delete(`/tasks/${id}`),
  };
}

export const tasksApi = createTasksApi(http);
