import { describe, expect, test } from "bun:test";
import { ApiError, createHttp } from "../../http";
import { CORRELATION_HEADER } from "../../logger";
import { createTasksApi } from "./api";

type Call = { readonly url: string; readonly init: RequestInit | undefined };

function fakeServer(status: number, body: unknown) {
  const calls: Call[] = [];
  const fetchFn = async (url: string, init?: RequestInit) => {
    calls.push({ url, init });
    return new Response(body === undefined ? null : JSON.stringify(body), { status });
  };
  return { calls, api: createTasksApi(createHttp(fetchFn, "http://api.test/api")) };
}

const wire = { id: 1, title: "Ship", notes: null, done: false, created_at: "2026-12-11T10:00:00Z" };

describe("tasks api talks to the Laravel Rust routes", () => {
  test("the open filter calls GET /tasks?done=false", async () => {
    const { calls, api } = fakeServer(200, [wire]);
    const tasks = await api.list("open");
    expect(calls[0]?.url).toBe("http://api.test/api/tasks?done=false");
    expect(tasks).toHaveLength(1);
  });

  test("every call carries the correlation id so browser and backend logs match", async () => {
    const { calls, api } = fakeServer(200, wire);
    await api.get(1);
    const headers = new Headers(calls[0]?.init?.headers);
    expect(headers.get(CORRELATION_HEADER)).toMatch(/[0-9a-f-]{36}/);
  });

  test("toggling sends a PATCH with only the done field so other fields stay untouched", async () => {
    const { calls, api } = fakeServer(200, { ...wire, done: true });
    await api.update(1, { done: true });
    expect(calls[0]?.init?.method).toBe("PATCH");
    expect(calls[0]?.init?.body).toBe(JSON.stringify({ done: true }));
  });

  test("a 422 from the backend becomes an ApiError with the field message", async () => {
    const { api } = fakeServer(422, { message: "The title field is required.", errors: { title: ["The title field is required."] } });
    const error = await api.create({ title: "", notes: null }).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error instanceof ApiError && error.firstError("title")).toBe("The title field is required.");
  });

  test("a 204 on delete resolves without parsing a body", async () => {
    const { calls, api } = fakeServer(204, undefined);
    await expect(api.remove(3)).resolves.toBeUndefined();
    expect(calls[0]?.init?.method).toBe("DELETE");
  });
});
