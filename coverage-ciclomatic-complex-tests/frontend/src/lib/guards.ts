export type Obj = Readonly<Record<string, unknown>>;

export function isObj(raw: unknown): raw is Obj {
  return typeof raw === "object" && raw !== null && !Array.isArray(raw);
}
