import { isObj, type Obj } from "../../lib/guards";
import {
  OUTCOMES,
  PROJECTS,
  TEST_KINDS,
  type ComplexityReport,
  type ComplexityStats,
  type CoverageReport,
  type CoverageTotals,
  type FileCoverage,
  type FunctionComplexity,
  type KindSummary,
  type Metric,
  type ProjectSummary,
  type TestCase,
  type TestRun,
  type TestTotals,
} from "./types";

export class ParseError extends Error {
  constructor(path: string, expected: string) {
    super(`invalid report data at ${path}: expected ${expected}`);
    this.name = "ParseError";
  }
}

type Item<T> = (raw: unknown, path: string) => T;

function obj(raw: unknown, path: string): Obj {
  if (isObj(raw)) return raw;
  throw new ParseError(path, "object");
}

function num(raw: unknown, path: string): number {
  if (typeof raw === "number" && Number.isFinite(raw)) return raw;
  throw new ParseError(path, "number");
}

function str(raw: unknown, path: string): string {
  if (typeof raw === "string") return raw;
  throw new ParseError(path, "string");
}

function list<T>(raw: unknown, path: string, item: Item<T>): readonly T[] {
  if (!Array.isArray(raw)) throw new ParseError(path, "array");
  return raw.map((value, i) => item(value, `${path}[${i}]`));
}

function nullable<T>(raw: unknown, path: string, item: Item<T>): T | null {
  return raw === null || raw === undefined ? null : item(raw, path);
}

function oneOf<T extends string>(values: readonly T[]): Item<T> {
  return (raw, path) => {
    const found = values.find((v) => v === raw);
    if (found === undefined) throw new ParseError(path, values.join(" | "));
    return found;
  };
}

function field<T>(o: Obj, key: string, path: string, item: Item<T>): T {
  return item(o[key], `${path}.${key}`);
}

const metric: Item<Metric> = (raw, path) => {
  const o = obj(raw, path);
  return {
    covered: field(o, "covered", path, num),
    total: field(o, "total", path, num),
    percent: nullable(o.percent, `${path}.percent`, num),
  };
};

const coverageTotals: Item<CoverageTotals> = (raw, path) => {
  const o = obj(raw, path);
  return { lines: field(o, "lines", path, metric), branches: field(o, "branches", path, metric) };
};

const fileCoverage: Item<FileCoverage> = (raw, path) => {
  const o = obj(raw, path);
  return { file: field(o, "file", path, str), ...coverageTotals(o, path) };
};

const complexityStats: Item<ComplexityStats> = (raw, path) => {
  const o = obj(raw, path);
  return {
    functions: field(o, "functions", path, num),
    max: field(o, "max", path, num),
    average: field(o, "average", path, num),
    overTarget: field(o, "overTarget", path, num),
    overGate: field(o, "overGate", path, num),
    target: field(o, "target", path, num),
    gate: field(o, "gate", path, num),
  };
};

const functionComplexity: Item<FunctionComplexity> = (raw, path) => {
  const o = obj(raw, path);
  return {
    file: field(o, "file", path, str),
    line: field(o, "line", path, num),
    name: field(o, "name", path, str),
    cyclomatic: field(o, "cyclomatic", path, num),
  };
};

const testTotals: Item<TestTotals> = (raw, path) => {
  const o = obj(raw, path);
  return {
    total: field(o, "total", path, num),
    passed: field(o, "passed", path, num),
    failed: field(o, "failed", path, num),
    skipped: field(o, "skipped", path, num),
    seconds: field(o, "seconds", path, num),
  };
};

const testCase: Item<TestCase> = (raw, path) => {
  const o = obj(raw, path);
  return {
    name: field(o, "name", path, str),
    suite: field(o, "suite", path, str),
    seconds: field(o, "seconds", path, num),
    outcome: field(o, "outcome", path, oneOf(OUTCOMES)),
  };
};

const kindSummary: Item<KindSummary> = (raw, path) => {
  const o = obj(raw, path);
  return { kind: field(o, "kind", path, oneOf(TEST_KINDS)), totals: nullable(o.totals, `${path}.totals`, testTotals) };
};

const projectSummary: Item<ProjectSummary> = (raw, path) => {
  const o = obj(raw, path);
  return {
    project: field(o, "project", path, oneOf(PROJECTS)),
    coverage: nullable(o.coverage, `${path}.coverage`, coverageTotals),
    complexity: nullable(o.complexity, `${path}.complexity`, complexityStats),
    tests: field(o, "tests", path, (v, p) => list(v, p, kindSummary)),
  };
};

export function parseSummary(raw: unknown): readonly ProjectSummary[] {
  return list(raw, "summary", projectSummary);
}

export function parseCoverage(raw: unknown): CoverageReport {
  const o = obj(raw, "coverage");
  return { ...coverageTotals(o, "coverage"), files: field(o, "files", "coverage", (v, p) => list(v, p, fileCoverage)) };
}

export function parseComplexity(raw: unknown): ComplexityReport {
  const o = obj(raw, "complexity");
  return {
    stats: field(o, "stats", "complexity", complexityStats),
    functions: field(o, "functions", "complexity", (v, p) => list(v, p, functionComplexity)),
  };
}

export function parseTestRun(raw: unknown): TestRun {
  const o = obj(raw, "tests");
  return {
    kind: field(o, "kind", "tests", oneOf(TEST_KINDS)),
    totals: field(o, "totals", "tests", testTotals),
    cases: field(o, "cases", "tests", (v, p) => list(v, p, testCase)),
  };
}
