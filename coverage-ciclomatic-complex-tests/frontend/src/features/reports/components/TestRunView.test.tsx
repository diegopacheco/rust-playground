import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { aCase, aRun } from "../../../test/builders";
import { TestRunView } from "./TestRunView";

const run = aRun([aCase("quote_is_cheap", "passed"), aCase("quote_rounds_up", "failed"), aCase("legacy_rate", "skipped")]);
const names = () => screen.queryAllByRole("row").slice(1).map((r) => r.querySelector(".test-name")?.textContent);

test("the failed button shows only the failing tests so the cause of a red build is one click away", async () => {
  const user = userEvent.setup();
  render(<TestRunView run={run} />);
  await user.click(screen.getByRole("button", { name: "Failed" }));
  expect(names()).toEqual(["quote_rounds_up"]);
  expect(screen.getByRole("button", { name: "Failed" })).toHaveAttribute("aria-pressed", "true");
});

test("search narrows the list by name and says when nothing matches so an empty table is never ambiguous", async () => {
  const user = userEvent.setup();
  render(<TestRunView run={run} />);
  await user.type(screen.getByRole("searchbox", { name: "Search tests" }), "legacy");
  expect(names()).toEqual(["legacy_rate"]);
  await user.type(screen.getByRole("searchbox", { name: "Search tests" }), "zzz");
  expect(screen.getByText("No tests match this filter.")).toBeInTheDocument();
});

test("the run verdict counts failures so the header alone tells if the kind is green", () => {
  render(<TestRunView run={run} />);
  expect(screen.getByText("1 failed")).toBeInTheDocument();
});
