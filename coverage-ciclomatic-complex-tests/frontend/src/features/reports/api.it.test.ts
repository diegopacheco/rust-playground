import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, expect, test } from "vitest";
import { createHttp } from "../../lib/http";
import { createReportsApi } from "./api";

const seen: string[] = [];
let server: Server;
let api: ReturnType<typeof createReportsApi>;

const run = { kind: "e2e", totals: { total: 1, passed: 1, failed: 0, skipped: 0, seconds: 1.2 }, cases: [{ name: "overview loads", suite: "admin.spec.ts", seconds: 1.2, outcome: "passed" }] };
const summary = [{ project: "backend", coverage: null, complexity: null, tests: [{ kind: "unit", totals: null }] }];

beforeAll(async () => {
  server = createServer((req, res) => {
    seen.push(req.url ?? "");
    res.writeHead(200, { "content-type": "application/json" });
    res.end(JSON.stringify(req.url === "/api/reports/summary" ? summary : run));
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  api = createReportsApi(createHttp(`http://127.0.0.1:${(server.address() as AddressInfo).port}/api`));
});

afterAll(() => new Promise<void>((resolve) => server.close(() => resolve())));

test("the tests call hits the per project and kind url the rust api serves so both sides agree on paths", async () => {
  expect(await api.tests("frontend", "e2e")).toEqual(run);
  expect(seen).toContain("/api/reports/frontend/tests/e2e");
});

test("the summary is parsed from the real response so null reports reach the ui as null", async () => {
  expect(await api.summary()).toEqual(summary);
});
