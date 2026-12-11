import { PROJECTS, type Project, type TestKind } from "./types";

export const KINDS_BY_PROJECT: Readonly<Record<Project, readonly TestKind[]>> = {
  backend: ["unit", "property", "integration"],
  frontend: ["unit", "property", "integration", "e2e"],
};

export function toProject(raw: unknown): Project {
  return PROJECTS.find((p) => p === raw) ?? "backend";
}

export function toKind(project: Project, raw: unknown): TestKind {
  return KINDS_BY_PROJECT[project].find((k) => k === raw) ?? "unit";
}

export const KIND_LABELS: Readonly<Record<TestKind, string>> = {
  unit: "Unit",
  property: "Property based",
  integration: "Integration",
  e2e: "End to end",
};
