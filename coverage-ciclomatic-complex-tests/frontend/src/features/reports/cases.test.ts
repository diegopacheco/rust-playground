import { expect, test } from "vitest";
import { aCase } from "../../test/builders";
import { filterCases } from "./cases";

const cases = [aCase("quote_is_cheap", "passed"), aCase("quote_rounds_up", "failed"), aCase("Shipment cancels", "skipped", "ship::tests")];

test("the failed filter keeps only failed tests so a red build is read in one look", () => {
  expect(filterCases(cases, "failed", "").map((c) => c.name)).toEqual(["quote_rounds_up"]);
});

test("search ignores case and also matches the suite so people can find tests by module", () => {
  expect(filterCases(cases, "all", "SHIP::").map((c) => c.name)).toEqual(["Shipment cancels"]);
  expect(filterCases(cases, "all", " quote ").map((c) => c.name)).toEqual(["quote_is_cheap", "quote_rounds_up"]);
});
