import { createColumnHelper } from "@tanstack/react-table";
import { BRANCH_GATE, coverageTone, formatPercent, LINE_GATE } from "../format";
import type { FileCoverage, Metric } from "../types";
import { DataTable, useDataTable } from "./DataTable";
import { Pill } from "./Pill";

const column = createColumnHelper<FileCoverage>();

function sortValue(metric: Metric): number {
  return metric.percent ?? 101;
}

function MetricCell({ metric, gate }: { readonly metric: Metric; readonly gate: number }) {
  return (
    <span className="metric-cell">
      <Pill tone={coverageTone(metric, gate)}>{formatPercent(metric)}</Pill>
      <span className="muted">
        {metric.covered}/{metric.total}
      </span>
    </span>
  );
}

const columns = [
  column.accessor("file", { header: "File", cell: (c) => <code>{c.getValue()}</code> }),
  column.accessor((f) => sortValue(f.lines), {
    id: "lines",
    header: "Lines",
    sortDescFirst: false,
    cell: (c) => <MetricCell metric={c.row.original.lines} gate={LINE_GATE} />,
  }),
  column.accessor((f) => sortValue(f.branches), {
    id: "branches",
    header: "Branches",
    sortDescFirst: false,
    cell: (c) => <MetricCell metric={c.row.original.branches} gate={BRANCH_GATE} />,
  }),
];

export function CoverageTable({ files }: { readonly files: readonly FileCoverage[] }) {
  const table = useDataTable(files, columns, [{ id: "lines", desc: false }]);
  if (files.length === 0) return <p className="empty">The report has no files.</p>;
  return <DataTable table={table} label="Coverage per file" />;
}
