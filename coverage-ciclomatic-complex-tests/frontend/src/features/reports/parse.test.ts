import { expect, test } from "vitest";
import { ParseError, parseComplexity, parseCoverage, parseSummary, parseTestRun } from "./parse";

const summary = [
  {
    project: "frontend",
    coverage: null,
    complexity: { functions: 2, max: 3, average: 2, overTarget: 0, overGate: 0, target: 10, gate: 15 },
    tests: [{ kind: "e2e", totals: null }],
  },
];

test("a summary with missing reports parses to nulls so the ui can show not run", () => {
  expect(parseSummary(summary)).toEqual(summary);
});

test("an unknown test kind names the exact path so a backend change is found fast", () => {
  const bad = [{ ...summary[0], tests: [{ kind: "smoke", totals: null }] }];
  expect(() => parseSummary(bad)).toThrow(new ParseError("summary[0].tests[0].kind", "unit | property | integration | e2e"));
});

test("a percent of null is kept so files without branches are not shown as 0%", () => {
  const raw = { lines: { covered: 1, total: 1, percent: 100 }, branches: { covered: 0, total: 0, percent: null }, files: [] };
  expect(parseCoverage(raw).branches.percent).toBeNull();
});

test("a number sent as text is refused so the tables never sort strings as numbers", () => {
  const raw = { stats: { functions: "2", max: 3, average: 2, overTarget: 0, overGate: 0, target: 10, gate: 15 }, functions: [] };
  expect(() => parseComplexity(raw)).toThrow("invalid report data at complexity.stats.functions: expected number");
});

test("a test run that is not an object fails loud instead of showing an empty list", () => {
  expect(() => parseTestRun([])).toThrow("invalid report data at tests: expected object");
  expect(() => parseTestRun({ kind: "unit", totals: { total: 0, passed: 0, failed: 0, skipped: 0, seconds: 0 }, cases: {} })).toThrow(
    "invalid report data at tests.cases: expected array",
  );
});

test("a case name that is not text is refused so the table never renders undefined", () => {
  const raw = { kind: "unit", totals: { total: 1, passed: 1, failed: 0, skipped: 0, seconds: 0 }, cases: [{ name: 1, suite: "s", seconds: 0, outcome: "passed" }] };
  expect(() => parseTestRun(raw)).toThrow("invalid report data at tests.cases[0].name: expected string");
});
