import { createColumnHelper } from "@tanstack/react-table";
import { useState } from "react";
import { filterCases, type OutcomeFilter } from "../cases";
import { formatSeconds, testVerdict, type Tone } from "../format";
import type { Outcome, TestCase, TestRun } from "../types";
import { Stat } from "./ComplexityTable";
import { DataTable, useDataTable } from "./DataTable";
import { Pill } from "./Pill";

const column = createColumnHelper<TestCase>();

const OUTCOME_TONE: Readonly<Record<Outcome, Tone>> = { passed: "pass", failed: "fail", skipped: "warn" };

const FILTERS: readonly { readonly value: OutcomeFilter; readonly label: string }[] = [
  { value: "all", label: "All" },
  { value: "failed", label: "Failed" },
  { value: "passed", label: "Passed" },
  { value: "skipped", label: "Skipped" },
];

const columns = [
  column.accessor("outcome", { header: "Result", cell: (c) => <Pill tone={OUTCOME_TONE[c.getValue()]}>{c.getValue()}</Pill> }),
  column.accessor("name", { header: "Test", cell: (c) => <span className="test-name">{c.getValue()}</span> }),
  column.accessor("suite", { header: "Suite", cell: (c) => <span className="muted">{c.getValue()}</span> }),
  column.accessor("seconds", { header: "Time", cell: (c) => formatSeconds(c.getValue()) }),
];

function CaseTable({ cases }: { readonly cases: readonly TestCase[] }) {
  const table = useDataTable(cases, columns, []);
  return <DataTable table={table} label="Test cases" />;
}

export function TestRunView({ run }: { readonly run: TestRun }) {
  const [outcome, setOutcome] = useState<OutcomeFilter>("all");
  const [query, setQuery] = useState("");
  const visible = filterCases(run.cases, outcome, query);
  const verdict = testVerdict(run.totals);
  return (
    <div className="stack">
      <div className="stats">
        <Stat label="Total" value={run.totals.total} />
        <Stat label="Passed" value={run.totals.passed} />
        <Stat label="Failed" value={run.totals.failed} />
        <Stat label="Skipped" value={run.totals.skipped} />
        <Stat label="Time" value={formatSeconds(run.totals.seconds)} />
        <Pill tone={verdict.tone}>{verdict.label}</Pill>
      </div>
      <div className="toolbar">
        <div role="group" aria-label="Filter by result" className="segmented">
          {FILTERS.map((f) => (
            <button key={f.value} type="button" aria-pressed={f.value === outcome} onClick={() => setOutcome(f.value)}>
              {f.label}
            </button>
          ))}
        </div>
        <input type="search" aria-label="Search tests" placeholder="Search by test or suite name" value={query} onChange={(e) => setQuery(e.target.value)} />
      </div>
      {visible.length === 0 ? <p className="empty">No tests match this filter.</p> : <CaseTable key={`${outcome}-${query}`} cases={visible} />}
    </div>
  );
}
