import { config } from "../config";
import { isObj } from "./guards";
import { CORRELATION_HEADER, currentCorrelationId, logger } from "./logger";

export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}

export type Http = {
  readonly get: <T>(path: string, parse: (raw: unknown) => T) => Promise<T>;
};

async function errorMessage(res: Response): Promise<string> {
  const isJson = res.headers.get("content-type")?.includes("application/json") ?? false;
  if (!isJson) return (await res.text()) || `HTTP ${res.status}`;
  const body: unknown = await res.json();
  return isObj(body) && typeof body.error === "string" ? body.error : `HTTP ${res.status}`;
}

export function createHttp(baseUrl: string): Http {
  return {
    get: async (path, parse) => {
      const res = await fetch(`${baseUrl}${path}`, {
        headers: { Accept: "application/json", [CORRELATION_HEADER]: currentCorrelationId() },
      });
      if (!res.ok) {
        const message = await errorMessage(res);
        logger.error("api request failed", { path, status: res.status });
        throw new ApiError(res.status, message);
      }
      return parse(await res.json());
    },
  };
}

export const http = createHttp(config.apiUrl);
