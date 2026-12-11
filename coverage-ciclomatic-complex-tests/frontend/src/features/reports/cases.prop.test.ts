import fc from "fast-check";
import { expect, test } from "vitest";
import { filterCases } from "./cases";
import { OUTCOMES, type TestCase } from "./types";

const testCase = fc.record({
  name: fc.string(),
  suite: fc.string(),
  seconds: fc.double({ min: 0, max: 10, noNaN: true }),
  outcome: fc.constantFrom(...OUTCOMES),
});

test("filtering never invents or changes a case for any list so the counts shown stay true", () => {
  fc.assert(
    fc.property(fc.array(testCase), fc.constantFrom("all" as const, ...OUTCOMES), fc.string(), (cases: TestCase[], outcome, query) => {
      const visible = filterCases(cases, outcome, query);
      expect(visible.every((c) => cases.includes(c))).toBe(true);
      expect(visible.every((c) => outcome === "all" || c.outcome === outcome)).toBe(true);
    }),
  );
});

test("the all filter with an empty search shows every case for any list so nothing is hidden by default", () => {
  fc.assert(
    fc.property(fc.array(testCase), (cases: TestCase[]) => {
      expect(filterCases(cases, "all", "")).toEqual(cases);
    }),
  );
});
