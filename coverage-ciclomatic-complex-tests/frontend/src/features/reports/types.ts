export const PROJECTS = ["backend", "frontend"] as const;
export type Project = (typeof PROJECTS)[number];

export const TEST_KINDS = ["unit", "property", "integration", "e2e"] as const;
export type TestKind = (typeof TEST_KINDS)[number];

export const OUTCOMES = ["passed", "failed", "skipped"] as const;
export type Outcome = (typeof OUTCOMES)[number];

export type Metric = { readonly covered: number; readonly total: number; readonly percent: number | null };
export type CoverageTotals = { readonly lines: Metric; readonly branches: Metric };
export type FileCoverage = { readonly file: string; readonly lines: Metric; readonly branches: Metric };
export type CoverageReport = CoverageTotals & { readonly files: readonly FileCoverage[] };

export type FunctionComplexity = {
  readonly file: string;
  readonly line: number;
  readonly name: string;
  readonly cyclomatic: number;
};

export type ComplexityStats = {
  readonly functions: number;
  readonly max: number;
  readonly average: number;
  readonly overTarget: number;
  readonly overGate: number;
  readonly target: number;
  readonly gate: number;
};

export type ComplexityReport = { readonly stats: ComplexityStats; readonly functions: readonly FunctionComplexity[] };

export type TestCase = { readonly name: string; readonly suite: string; readonly seconds: number; readonly outcome: Outcome };

export type TestTotals = {
  readonly total: number;
  readonly passed: number;
  readonly failed: number;
  readonly skipped: number;
  readonly seconds: number;
};

export type TestRun = { readonly kind: TestKind; readonly totals: TestTotals; readonly cases: readonly TestCase[] };

export type KindSummary = { readonly kind: TestKind; readonly totals: TestTotals | null };

export type ProjectSummary = {
  readonly project: Project;
  readonly coverage: CoverageTotals | null;
  readonly complexity: ComplexityStats | null;
  readonly tests: readonly KindSummary[];
};
