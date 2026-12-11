import { render, screen, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { aFunction, stats } from "../../../test/builders";
import { ComplexityStatsView, ComplexityTable } from "./ComplexityTable";

test("the most complex function is listed first and marked over gate so refactoring starts there", () => {
  render(<ComplexityTable functions={[aFunction("small", 2), aFunction("huge", 17), aFunction("mid", 12)]} stats={stats({ max: 17 })} />);
  const rows = screen.getAllByRole("row").slice(1);
  expect(rows.map((r) => within(r).getAllByRole("cell")[1].textContent)).toEqual(["huge", "mid", "small"]);
  expect(rows[0]).toHaveTextContent("over gate");
  expect(rows[1]).toHaveTextContent("over target");
});

test("more than 50 functions are paged so the browser stays fast on big codebases", () => {
  const many = Array.from({ length: 51 }, (_, i) => aFunction(`f${i}`, 1));
  render(<ComplexityTable functions={many} stats={stats()} />);
  expect(screen.getByText("Page 1 of 2")).toBeInTheDocument();
});

test("stats say how many functions break the gate so the build result is visible without the table", () => {
  render(<ComplexityStatsView stats={stats({ overGate: 2 })} />);
  expect(screen.getByText("2 over gate")).toBeInTheDocument();
});

test("an empty scan says no functions were found instead of an empty table", () => {
  render(<ComplexityTable functions={[]} stats={stats()} />);
  expect(screen.getByText("No functions were found in the scan.")).toBeInTheDocument();
});
