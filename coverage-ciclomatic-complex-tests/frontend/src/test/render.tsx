import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import type { ReactElement } from "react";
import type { ReportsApi } from "../features/reports/api";
import { ReportsApiProvider } from "../features/reports/ports";
import { fakeApi } from "./builders";

export function renderWithProviders(ui: ReactElement, api: ReportsApi = fakeApi()) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <ReportsApiProvider api={api}>{ui}</ReportsApiProvider>
    </QueryClientProvider>,
  );
}
