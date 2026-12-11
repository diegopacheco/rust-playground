import type { Metric, TestTotals } from "./types";

export const LINE_GATE = 80;
export const BRANCH_GATE = 70;

export type Tone = "pass" | "warn" | "fail" | "none";

export function formatPercent(metric: Metric): string {
  return metric.percent === null ? "n/a" : `${metric.percent.toFixed(1)}%`;
}

export function coverageTone(metric: Metric, gate: number): Tone {
  if (metric.percent === null) return "none";
  return metric.percent >= gate ? "pass" : "fail";
}

export function complexityTone(cyclomatic: number, target: number, gate: number): Tone {
  if (cyclomatic > gate) return "fail";
  return cyclomatic > target ? "warn" : "pass";
}

export type TestVerdict = { readonly tone: Tone; readonly label: string };

export function testVerdict(totals: TestTotals | null): TestVerdict {
  if (totals === null) return { tone: "none", label: "not run" };
  if (totals.total === 0) return { tone: "fail", label: "0 tests ran" };
  if (totals.failed > 0) return { tone: "fail", label: `${totals.failed} failed` };
  return { tone: "pass", label: "all passed" };
}

export function formatSeconds(seconds: number): string {
  return seconds < 1 ? `${Math.round(seconds * 1000)} ms` : `${seconds.toFixed(2)} s`;
}
