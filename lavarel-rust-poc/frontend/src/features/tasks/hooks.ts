import { useMutation, useMutationState, useQuery, useQueryClient } from "@tanstack/react-query";
import { logger } from "../../logger";
import { tasksApi } from "./api";
import type { NewTask, Task, TaskFilter, TaskId, TaskPatch } from "./types";

export const taskKeys = {
  all: ["tasks"] as const,
  lists: () => [...taskKeys.all, "list"] as const,
  list: (filter: TaskFilter) => [...taskKeys.lists(), filter] as const,
  detail: (id: TaskId) => [...taskKeys.all, "detail", id] as const,
};

export function useTasks(filter: TaskFilter) {
  return useQuery({ queryKey: taskKeys.list(filter), queryFn: () => tasksApi.list(filter) });
}

export function useTask(id: TaskId) {
  return useQuery({ queryKey: taskKeys.detail(id), queryFn: () => tasksApi.get(id) });
}

export function useCreateTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: NewTask) => tasksApi.create(input),
    onSuccess: (task) => {
      logger.info("task created", { taskId: task.id });
      return queryClient.invalidateQueries({ queryKey: taskKeys.lists() });
    },
  });
}

type ListSnapshot = ReadonlyArray<readonly [readonly unknown[], readonly Task[] | undefined]>;

const toggleKey = [...taskKeys.all, "toggle"] as const;

export function useToggleTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationKey: toggleKey,
    mutationFn: (task: Task) => tasksApi.update(task.id, { done: !task.done }),
    onMutate: async (task): Promise<ListSnapshot> => {
      await queryClient.cancelQueries({ queryKey: taskKeys.lists() });
      const snapshot = queryClient.getQueriesData<readonly Task[]>({ queryKey: taskKeys.lists() });
      queryClient.setQueriesData<readonly Task[]>({ queryKey: taskKeys.lists() }, (tasks) =>
        tasks?.map((t) => (t.id === task.id ? { ...t, done: !t.done } : t)),
      );
      return snapshot;
    },
    onError: (error, task, snapshot) => {
      snapshot?.forEach(([key, data]) => queryClient.setQueryData(key, data));
      logger.error("task toggle failed", { taskId: task.id, message: error.message });
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: taskKeys.all }),
  });
}

export function useLastToggleError(): Error | undefined {
  const errors = useMutationState({
    filters: { mutationKey: toggleKey, status: "error" },
    select: (mutation) => mutation.state.error,
  });
  return errors.at(-1) ?? undefined;
}

export function useUpdateTask(id: TaskId) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (patch: TaskPatch) => tasksApi.update(id, patch),
    onSuccess: (task) => {
      queryClient.setQueryData(taskKeys.detail(id), task);
      return queryClient.invalidateQueries({ queryKey: taskKeys.lists() });
    },
  });
}

export function useDeleteTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: TaskId) => tasksApi.remove(id),
    onSuccess: (_, id) => {
      logger.info("task deleted", { taskId: id });
      queryClient.removeQueries({ queryKey: taskKeys.detail(id) });
      return queryClient.invalidateQueries({ queryKey: taskKeys.lists() });
    },
  });
}
