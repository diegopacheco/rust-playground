import { describe, expect, test } from "vitest";
import { metric, totals } from "../../test/builders";
import { complexityTone, coverageTone, formatPercent, formatSeconds, testVerdict } from "./format";

describe("coverage tone", () => {
  test("coverage exactly at the gate passes so the UI agrees with the build script", () => {
    expect(coverageTone(metric(80, 100, 80), 80)).toBe("pass");
    expect(coverageTone(metric(7999, 10000, 79.99), 80)).toBe("fail");
  });

  test("a file without branches shows n/a in a neutral tone so it is not painted as untested", () => {
    expect(formatPercent(metric(0, 0, null))).toBe("n/a");
    expect(coverageTone(metric(0, 0, null), 70)).toBe("none");
  });

  test("percent keeps one decimal so 79.96 is not rounded into a fake pass", () => {
    expect(formatPercent(metric(1, 1, 79.96))).toBe("80.0%");
    expect(coverageTone(metric(1, 1, 79.96), 80)).toBe("fail");
  });
});

describe("complexity tone", () => {
  test("target 10 warns and gate 15 fails so the colors match the two limits of the build", () => {
    expect(complexityTone(10, 10, 15)).toBe("pass");
    expect(complexityTone(11, 10, 15)).toBe("warn");
    expect(complexityTone(15, 10, 15)).toBe("warn");
    expect(complexityTone(16, 10, 15)).toBe("fail");
  });
});

describe("test verdict", () => {
  test("a kind that never ran says not run so missing suites are not shown as green", () => {
    expect(testVerdict(null)).toEqual({ tone: "none", label: "not run" });
  });

  test("a run with zero tests fails so a broken filter cannot pass vacuously", () => {
    expect(testVerdict(totals({ total: 0, passed: 0 }))).toEqual({ tone: "fail", label: "0 tests ran" });
  });

  test("one failed test makes the kind red and says how many failed", () => {
    expect(testVerdict(totals({ passed: 1, failed: 2 }))).toEqual({ tone: "fail", label: "2 failed" });
    expect(testVerdict(totals())).toEqual({ tone: "pass", label: "all passed" });
  });
});

test("short runs show milliseconds and long runs seconds so both stay readable", () => {
  expect(formatSeconds(0.0042)).toBe("4 ms");
  expect(formatSeconds(1.5)).toBe("1.50 s");
});
