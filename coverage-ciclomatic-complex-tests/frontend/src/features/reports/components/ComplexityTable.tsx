import { createColumnHelper } from "@tanstack/react-table";
import { complexityTone, type Tone } from "../format";
import type { ComplexityStats, FunctionComplexity } from "../types";
import { DataTable, useDataTable } from "./DataTable";
import { Pill } from "./Pill";

const column = createColumnHelper<FunctionComplexity>();

const LEVEL_TEXT: Readonly<Record<Tone, string>> = {
  pass: "ok",
  warn: "over target",
  fail: "over gate",
  none: "",
};

function buildColumns(stats: ComplexityStats) {
  return [
    column.accessor("cyclomatic", {
      header: "Cyclomatic",
      cell: (c) => (
        <span className="cc-cell">
          <strong>{c.getValue()}</strong>
          <span className="cc-bar" style={{ width: `${(c.getValue() / Math.max(stats.max, 1)) * 100}%` }} />
        </span>
      ),
    }),
    column.accessor("name", { header: "Function", cell: (c) => <code>{c.getValue()}</code> }),
    column.accessor((f) => `${f.file}:${f.line}`, { id: "location", header: "Location", cell: (c) => <span className="muted">{c.getValue()}</span> }),
    column.accessor((f) => complexityTone(f.cyclomatic, stats.target, stats.gate), {
      id: "level",
      header: "Level",
      cell: (c) => <Pill tone={c.getValue()}>{LEVEL_TEXT[c.getValue()]}</Pill>,
    }),
  ];
}

type Props = { readonly functions: readonly FunctionComplexity[]; readonly stats: ComplexityStats };

export function ComplexityTable({ functions, stats }: Props) {
  const table = useDataTable(functions, buildColumns(stats), [{ id: "cyclomatic", desc: true }]);
  if (functions.length === 0) return <p className="empty">No functions were found in the scan.</p>;
  return <DataTable table={table} label="Cyclomatic complexity per function" />;
}

export function ComplexityStatsView({ stats }: { readonly stats: ComplexityStats }) {
  const passed = stats.overGate === 0;
  return (
    <div className="stats">
      <Stat label="Functions" value={stats.functions} />
      <Stat label="Max" value={stats.max} />
      <Stat label="Average" value={stats.average.toFixed(2)} />
      <Stat label={`Over target (${stats.target})`} value={stats.overTarget} />
      <Stat label={`Over gate (${stats.gate})`} value={stats.overGate} />
      <Pill tone={passed ? "pass" : "fail"}>{passed ? "gate passed" : `${stats.overGate} over gate`}</Pill>
    </div>
  );
}

export function Stat({ label, value }: { readonly label: string; readonly value: string | number }) {
  return (
    <div className="stat">
      <span className="stat-value">{value}</span>
      <span className="stat-label">{label}</span>
    </div>
  );
}
