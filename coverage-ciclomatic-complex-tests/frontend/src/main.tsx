import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createRouter, RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { createReportsApi } from "./features/reports/api";
import { ReportsApiProvider } from "./features/reports/ports";
import { http } from "./lib/http";
import { routeTree } from "./routeTree.gen";
import "./styles.css";

const router = createRouter({ routeTree });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

const queryClient = new QueryClient({ defaultOptions: { queries: { staleTime: 30_000, retry: 1 } } });
const root = document.getElementById("root");
if (root === null) throw new Error("root element is missing");

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <ReportsApiProvider api={createReportsApi(http)}>
        <RouterProvider router={router} />
      </ReportsApiProvider>
    </QueryClientProvider>
  </StrictMode>,
);
