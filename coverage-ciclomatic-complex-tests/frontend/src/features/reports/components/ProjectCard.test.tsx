import { render, screen, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { aSummary } from "../../../test/builders";
import { ProjectCard } from "./ProjectCard";

const renderCard = (summary = aSummary()) => render(<ProjectCard summary={summary} renderKind={(k) => k} />);

test("branches under 70% are flagged below the gate so the team sees which number blocks the build", () => {
  renderCard();
  expect(screen.getByRole("meter", { name: "Lines coverage" })).toHaveAttribute("aria-valuenow", "85");
  expect(screen.getByText("meets 80% gate")).toBeInTheDocument();
  expect(screen.getByText("below 70% gate")).toBeInTheDocument();
});

test("each test type has its own row with its own verdict so a missing or empty suite stands out", () => {
  renderCard();
  const table = screen.getByRole("table", { name: "Backend (Rust) tests by type" });
  expect(within(table).getByRole("row", { name: /unit/ })).toHaveTextContent("all passed");
  expect(within(table).getByRole("row", { name: /property/ })).toHaveTextContent("not run");
  expect(within(table).getByRole("row", { name: /integration/ })).toHaveTextContent("0 tests ran");
});

test("a project without reports tells which script to run so the empty card is actionable", () => {
  renderCard(aSummary({ project: "frontend", coverage: null, complexity: null }));
  expect(screen.getByText("No coverage report yet. Run ./scripts/coverage-test.sh")).toBeInTheDocument();
  expect(screen.getByText("No complexity report yet. Run ./scripts/complexity-test.sh")).toBeInTheDocument();
});
