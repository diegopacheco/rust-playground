import { createContext, useContext, type ReactNode } from "react";
import type { ReportsApi } from "./api";

const ReportsApiContext = createContext<ReportsApi | null>(null);

export function ReportsApiProvider({ api, children }: { readonly api: ReportsApi; readonly children: ReactNode }) {
  return <ReportsApiContext value={api}>{children}</ReportsApiContext>;
}

export function useReportsApi(): ReportsApi {
  const api = useContext(ReportsApiContext);
  if (api === null) throw new Error("ReportsApiProvider is missing");
  return api;
}
