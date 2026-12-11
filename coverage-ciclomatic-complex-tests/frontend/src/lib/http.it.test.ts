import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, expect, test, vi } from "vitest";
import { ApiError, createHttp } from "./http";
import { currentCorrelationId } from "./logger";

let server: Server;
let baseUrl: string;

beforeAll(async () => {
  server = createServer((req, res) => {
    if (req.url === "/api/echo") {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify({ correlation: req.headers["x-correlation-id"] }));
    } else if (req.url === "/api/missing") {
      res.writeHead(404, { "content-type": "application/json" });
      res.end(JSON.stringify({ error: "report backend/tests-unit.xml not found" }));
    } else {
      res.writeHead(502, { "content-type": "text/plain" });
      res.end("bad gateway");
    }
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  baseUrl = `http://127.0.0.1:${port}/api`;
});

afterAll(() => new Promise<void>((resolve) => server.close(() => resolve())));

const correlation = (raw: unknown): string => (typeof raw === "object" && raw !== null && "correlation" in raw ? String(raw.correlation) : "");

test("every call carries the session correlation id so browser and backend logs can be joined", async () => {
  expect(await createHttp(baseUrl).get("/echo", correlation)).toBe(currentCorrelationId());
});

test("a json error body becomes an ApiError with the server message so the ui shows the real reason", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  await expect(createHttp(baseUrl).get("/missing", correlation)).rejects.toMatchObject({
    name: "ApiError",
    status: 404,
    message: "report backend/tests-unit.xml not found",
  });
});

test("a plain text error from a proxy is kept as the message so gateway failures are not hidden", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  await expect(createHttp(baseUrl).get("/down", correlation)).rejects.toEqual(new ApiError(502, "bad gateway"));
});
