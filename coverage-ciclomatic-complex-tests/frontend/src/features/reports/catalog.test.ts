import { expect, test } from "vitest";
import { toKind, toProject } from "./catalog";

test("an unknown project in the url falls back to the backend so the page never breaks on a bad link", () => {
  expect(toProject("secrets")).toBe("backend");
  expect(toProject("frontend")).toBe("frontend");
});

test("e2e is only valid for the admin ui so the backend never requests a report that cannot exist", () => {
  expect(toKind("backend", "e2e")).toBe("unit");
  expect(toKind("frontend", "e2e")).toBe("e2e");
});
