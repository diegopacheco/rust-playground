import type { ReportsApi } from "../features/reports/api";
import { ApiError } from "../lib/http";
import type {
  ComplexityStats,
  FunctionComplexity,
  KindSummary,
  Metric,
  Outcome,
  ProjectSummary,
  TestCase,
  TestRun,
  TestTotals,
} from "../features/reports/types";

export const metric = (covered: number, total: number, percent: number | null): Metric => ({ covered, total, percent });

export const totals = (overrides: Partial<TestTotals> = {}): TestTotals => ({
  total: 3,
  passed: 3,
  failed: 0,
  skipped: 0,
  seconds: 0.12,
  ...overrides,
});

export const kind = (k: KindSummary["kind"], t: TestTotals | null): KindSummary => ({ kind: k, totals: t });

export const stats = (overrides: Partial<ComplexityStats> = {}): ComplexityStats => ({
  functions: 40,
  max: 9,
  average: 2.5,
  overTarget: 0,
  overGate: 0,
  target: 10,
  gate: 15,
  ...overrides,
});

export const aSummary = (overrides: Partial<ProjectSummary> = {}): ProjectSummary => ({
  project: "backend",
  coverage: { lines: metric(85, 100, 85), branches: metric(6, 10, 60) },
  complexity: stats(),
  tests: [kind("unit", totals()), kind("property", null), kind("integration", totals({ total: 0, passed: 0 }))],
  ...overrides,
});

export const aCase = (name: string, outcome: Outcome, suite = "parcelhub"): TestCase => ({ name, suite, seconds: 0.01, outcome });

export const aRun = (cases: readonly TestCase[]): TestRun => ({
  kind: "unit",
  totals: {
    total: cases.length,
    passed: cases.filter((c) => c.outcome === "passed").length,
    failed: cases.filter((c) => c.outcome === "failed").length,
    skipped: cases.filter((c) => c.outcome === "skipped").length,
    seconds: 0.05,
  },
  cases,
});

export const aFunction = (name: string, cyclomatic: number): FunctionComplexity => ({ file: "src/a.rs", line: 1, name, cyclomatic });

const notFound = () => Promise.reject(new ApiError(404, "report not found"));

export const fakeApi = (overrides: Partial<ReportsApi> = {}): ReportsApi => ({
  summary: notFound,
  coverage: notFound,
  complexity: notFound,
  tests: notFound,
  ...overrides,
});
