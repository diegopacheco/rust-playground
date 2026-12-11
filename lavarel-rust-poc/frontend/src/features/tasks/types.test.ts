import { describe, expect, test } from "bun:test";
import { ApiError } from "../../http";
import { blankToNull, filterQuery, parseFilter, parseTask, parseTaskId, parseTasks, titleError, TITLE_MAX } from "./types";

const wire = { id: 7, title: "Ship", notes: null, done: false, created_at: "2026-12-11T10:00:00Z", updated_at: "2026-12-11T10:00:00Z" };

describe("parseTask keeps bad backend data out of the UI", () => {
  test("maps the snake_case wire format to the UI shape", () => {
    expect(parseTask(wire)).toEqual({ id: 7, title: "Ship", notes: null, done: false, createdAt: "2026-12-11T10:00:00Z" });
  });

  test("rejects a task whose done flag is not a boolean", () => {
    expect(() => parseTask({ ...wire, done: "yes" })).toThrow(ApiError);
  });

  test("rejects a list payload that is not an array", () => {
    expect(() => parseTasks({ data: [wire] })).toThrow(ApiError);
  });
});

describe("filters map to the backend done query", () => {
  test("unknown search values fall back to all tasks instead of breaking the page", () => {
    expect(parseFilter("archived")).toBe("all");
    expect(parseFilter(undefined)).toBe("all");
  });

  test("open and done ask the backend for the matching done flag", () => {
    expect(filterQuery("all")).toBe("");
    expect(filterQuery("open")).toBe("?done=false");
    expect(filterQuery("done")).toBe("?done=true");
  });
});

describe("client validation mirrors the backend rules", () => {
  test("blank titles are refused before a request is sent", () => {
    expect(titleError("   ")).toBe("Title is required");
  });

  test("titles over the backend limit are refused", () => {
    expect(titleError("x".repeat(TITLE_MAX + 1))).toContain(String(TITLE_MAX));
    expect(titleError("x".repeat(TITLE_MAX))).toBeUndefined();
  });

  test("blank notes are sent as null so the backend clears the column", () => {
    expect(blankToNull("  ")).toBeNull();
    expect(blankToNull(" hi ")).toBe("hi");
  });

  test("route ids must be positive integers", () => {
    expect(parseTaskId("12")).toBe(12);
    expect(() => parseTaskId("abc")).toThrow(ApiError);
    expect(() => parseTaskId("0")).toThrow(ApiError);
  });
});
