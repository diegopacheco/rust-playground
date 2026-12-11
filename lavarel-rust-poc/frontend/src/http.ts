import { config } from "./config";
import { CORRELATION_HEADER, currentCorrelationId } from "./logger";

export type FieldErrors = Readonly<Record<string, readonly string[]>>;

export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
    readonly fieldErrors: FieldErrors = {},
  ) {
    super(message);
  }

  firstError(field: string): string | undefined {
    return this.fieldErrors[field]?.[0];
  }
}

type Parse<T> = (raw: unknown) => T;
type Fetch = (input: string, init?: RequestInit) => Promise<Response>;

export function createHttp(fetchFn: Fetch, baseUrl: string) {
  async function request<T>(path: string, parse: Parse<T>, init?: RequestInit): Promise<T> {
    const res = await fetchFn(`${baseUrl}${path}`, {
      ...init,
      headers: {
        Accept: "application/json",
        "Content-Type": "application/json",
        [CORRELATION_HEADER]: currentCorrelationId(),
      },
    });
    if (!res.ok) throw await toApiError(res);
    if (res.status === 204) return parse(undefined);
    return parse(await res.json());
  }

  return {
    get: <T>(path: string, parse: Parse<T>) => request(path, parse),
    post: <T>(path: string, body: unknown, parse: Parse<T>) =>
      request(path, parse, { method: "POST", body: JSON.stringify(body) }),
    patch: <T>(path: string, body: unknown, parse: Parse<T>) =>
      request(path, parse, { method: "PATCH", body: JSON.stringify(body) }),
    delete: (path: string) => request(path, () => undefined, { method: "DELETE" }),
  };
}

export type Http = ReturnType<typeof createHttp>;

async function toApiError(res: Response): Promise<ApiError> {
  const body: unknown = await res.json().catch(() => undefined);
  if (typeof body !== "object" || body === null) return new ApiError(res.status, res.statusText);
  const message = "message" in body && typeof body.message === "string" ? body.message : res.statusText;
  const errors = "errors" in body ? parseFieldErrors(body.errors) : {};
  return new ApiError(res.status, message, errors);
}

function parseFieldErrors(raw: unknown): FieldErrors {
  if (typeof raw !== "object" || raw === null) return {};
  return Object.fromEntries(
    Object.entries(raw).map(([field, messages]) => [
      field,
      Array.isArray(messages) ? messages.filter((m): m is string => typeof m === "string") : [],
    ]),
  );
}

export const http = createHttp((input, init) => fetch(input, init), config.apiUrl);
