import type { Outcome, TestCase } from "./types";

export type OutcomeFilter = Outcome | "all";

export function filterCases(cases: readonly TestCase[], outcome: OutcomeFilter, query: string): readonly TestCase[] {
  const needle = query.trim().toLowerCase();
  return cases.filter(
    (c) =>
      (outcome === "all" || c.outcome === outcome) &&
      (c.name.toLowerCase().includes(needle) || c.suite.toLowerCase().includes(needle)),
  );
}
