import fc from "fast-check";
import { expect, test } from "vitest";
import { coverageTone, testVerdict } from "./format";

test("coverage passes exactly when the percent reaches the gate for any value so the ui never contradicts the build", () => {
  fc.assert(
    fc.property(fc.double({ min: 0, max: 100, noNaN: true }), fc.integer({ min: 0, max: 100 }), (percent, gate) => {
      expect(coverageTone({ covered: 1, total: 1, percent }, gate) === "pass").toBe(percent >= gate);
    }),
  );
});

test("a kind is green only when tests ran and none failed for any counts so vacuous runs never pass", () => {
  fc.assert(
    fc.property(fc.nat(500), fc.nat(500), fc.nat(500), (passed, failed, skipped) => {
      const total = passed + failed + skipped;
      const verdict = testVerdict({ total, passed, failed, skipped, seconds: 0 });
      expect(verdict.tone === "pass").toBe(total > 0 && failed === 0);
    }),
  );
});
