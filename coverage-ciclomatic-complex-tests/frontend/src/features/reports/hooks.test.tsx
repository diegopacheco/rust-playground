import { renderHook, waitFor } from "@testing-library/react";
import { expect, test } from "vitest";
import { aFunction, aRun, fakeApi, metric, stats } from "../../test/builders";
import { useComplexity, useCoverage, useTestRun } from "./hooks";
import type { ReportsApi } from "./api";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ReportsApiProvider } from "./ports";
import type { ReactNode } from "react";

function wrapperFor(api: ReportsApi) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return ({ children }: { readonly children: ReactNode }) => (
    <QueryClientProvider client={client}>
      <ReportsApiProvider api={api}>{children}</ReportsApiProvider>
    </QueryClientProvider>
  );
}

test("each project and kind asks the api for its own report so cached data of another kind is never shown", async () => {
  const asked: string[] = [];
  const api = fakeApi({
    tests: async (project, kind) => {
      asked.push(`${project}/${kind}`);
      return aRun([]);
    },
    coverage: async (project) => {
      asked.push(`${project}/coverage`);
      return { lines: metric(1, 1, 100), branches: metric(1, 1, 100), files: [] };
    },
    complexity: async (project) => {
      asked.push(`${project}/complexity`);
      return { stats: stats(), functions: [aFunction("a", 1)] };
    },
  });
  const wrapper = wrapperFor(api);
  const runs = renderHook(() => [useTestRun("frontend", "e2e"), useTestRun("backend", "unit"), useCoverage("frontend"), useComplexity("backend")], { wrapper });
  await waitFor(() => expect(runs.result.current.every((q) => q.isSuccess)).toBe(true));
  expect(asked.sort()).toEqual(["backend/complexity", "backend/unit", "frontend/coverage", "frontend/e2e"]);
});

test("using the hooks without the api provider fails with a clear message so wiring mistakes are found at once", () => {
  expect(() => renderHook(() => useCoverage("backend"))).toThrow("ReportsApiProvider is missing");
});
