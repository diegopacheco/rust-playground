import { useQuery } from "@tanstack/react-query";
import { useReportsApi } from "./ports";
import type { Project, TestKind } from "./types";

export const reportKeys = {
  all: ["reports"] as const,
  summary: () => [...reportKeys.all, "summary"] as const,
  coverage: (project: Project) => [...reportKeys.all, "coverage", project] as const,
  complexity: (project: Project) => [...reportKeys.all, "complexity", project] as const,
  tests: (project: Project, kind: TestKind) => [...reportKeys.all, "tests", project, kind] as const,
};

export function useSummary() {
  const api = useReportsApi();
  return useQuery({ queryKey: reportKeys.summary(), queryFn: () => api.summary() });
}

export function useCoverage(project: Project) {
  const api = useReportsApi();
  return useQuery({ queryKey: reportKeys.coverage(project), queryFn: () => api.coverage(project) });
}

export function useComplexity(project: Project) {
  const api = useReportsApi();
  return useQuery({ queryKey: reportKeys.complexity(project), queryFn: () => api.complexity(project) });
}

export function useTestRun(project: Project, kind: TestKind) {
  const api = useReportsApi();
  return useQuery({ queryKey: reportKeys.tests(project, kind), queryFn: () => api.tests(project, kind) });
}
