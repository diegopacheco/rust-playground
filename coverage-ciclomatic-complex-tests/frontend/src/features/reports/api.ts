import type { Http } from "../../lib/http";
import { parseComplexity, parseCoverage, parseSummary, parseTestRun } from "./parse";
import type { ComplexityReport, CoverageReport, Project, ProjectSummary, TestKind, TestRun } from "./types";

export type ReportsApi = {
  readonly summary: () => Promise<readonly ProjectSummary[]>;
  readonly coverage: (project: Project) => Promise<CoverageReport>;
  readonly complexity: (project: Project) => Promise<ComplexityReport>;
  readonly tests: (project: Project, kind: TestKind) => Promise<TestRun>;
};

export function createReportsApi(http: Http): ReportsApi {
  return {
    summary: () => http.get("/reports/summary", parseSummary),
    coverage: (project) => http.get(`/reports/${project}/coverage`, parseCoverage),
    complexity: (project) => http.get(`/reports/${project}/complexity`, parseComplexity),
    tests: (project, kind) => http.get(`/reports/${project}/tests/${kind}`, parseTestRun),
  };
}
