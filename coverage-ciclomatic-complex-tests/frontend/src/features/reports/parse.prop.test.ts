import fc from "fast-check";
import { expect, test } from "vitest";
import { parseTestRun } from "./parse";
import { OUTCOMES, TEST_KINDS } from "./types";

const run = fc.record({
  kind: fc.constantFrom(...TEST_KINDS),
  totals: fc.record({ total: fc.nat(), passed: fc.nat(), failed: fc.nat(), skipped: fc.nat(), seconds: fc.double({ min: 0, max: 1e6, noNaN: true }) }),
  cases: fc.array(fc.record({ name: fc.string(), suite: fc.string(), seconds: fc.double({ min: 0, max: 100, noNaN: true }), outcome: fc.constantFrom(...OUTCOMES) })),
});

test("any test run the backend can send survives json and parsing unchanged so no case is lost on the wire", () => {
  fc.assert(
    fc.property(run, (r) => {
      expect(parseTestRun(JSON.parse(JSON.stringify(r)))).toEqual(JSON.parse(JSON.stringify(r)));
    }),
  );
});
