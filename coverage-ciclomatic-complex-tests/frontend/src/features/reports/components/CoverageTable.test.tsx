import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { metric } from "../../../test/builders";
import { CoverageTable } from "./CoverageTable";

const files = [
  { file: "src/a.rs", lines: metric(9, 10, 90), branches: metric(0, 0, null) },
  { file: "src/b.rs", lines: metric(1, 2, 50), branches: metric(1, 4, 25) },
];

const fileOrder = () => screen.getAllByRole("row").slice(1).map((r) => r.querySelector("code")?.textContent);

test("the least covered file is listed first so the biggest gap is the first thing seen", () => {
  render(<CoverageTable files={files} />);
  expect(fileOrder()).toEqual(["src/b.rs", "src/a.rs"]);
});

test("sorting by branches puts files without branches last so n/a never hides real gaps", async () => {
  const user = userEvent.setup();
  render(<CoverageTable files={[...files, { file: "src/c.rs", lines: metric(5, 5, 100), branches: metric(1, 2, 50) }]} />);
  await user.click(screen.getByRole("button", { name: "Branches" }));
  expect(fileOrder()).toEqual(["src/b.rs", "src/c.rs", "src/a.rs"]);
});

test("an empty report says so instead of rendering an empty table", () => {
  render(<CoverageTable files={[]} />);
  expect(screen.getByText("The report has no files.")).toBeInTheDocument();
});
