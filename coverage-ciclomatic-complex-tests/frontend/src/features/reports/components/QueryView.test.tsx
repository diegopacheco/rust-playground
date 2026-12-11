import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { ApiError } from "../../../lib/http";
import { aSummary, fakeApi } from "../../../test/builders";
import { renderWithProviders } from "../../../test/render";
import { useSummary } from "../hooks";
import { QueryView } from "./QueryView";

function Projects() {
  return <QueryView query={useSummary()}>{(list) => <p>{list.map((s) => s.project).join(",")}</p>}</QueryView>;
}

test("a failed load shows the server message and a retry that works so the user is never stuck", async () => {
  const user = userEvent.setup();
  let calls = 0;
  const api = fakeApi({
    summary: async () => {
      calls += 1;
      if (calls === 1) throw new ApiError(500, "report is malformed: eof");
      return [aSummary()];
    },
  });
  renderWithProviders(<Projects />, api);
  expect(await screen.findByRole("alert")).toHaveTextContent("report is malformed: eof");
  await user.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByText("backend")).toBeInTheDocument();
});

test("while loading a skeleton is shown so the layout appears at once", () => {
  renderWithProviders(<Projects />, fakeApi({ summary: () => new Promise(() => undefined) }));
  expect(screen.getByRole("status", { name: "Loading" })).toBeInTheDocument();
});
