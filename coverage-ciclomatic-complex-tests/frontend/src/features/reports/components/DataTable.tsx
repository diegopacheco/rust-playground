import {
  flexRender,
  getCoreRowModel,
  getPaginationRowModel,
  getSortedRowModel,
  useReactTable,
  type SortDirection,
  type SortingState,
  type Table,
  type TableOptions,
} from "@tanstack/react-table";
import { useMemo, useState } from "react";

const PAGE_SIZE = 50;

export function useDataTable<T>(rows: readonly T[], columns: TableOptions<T>["columns"], initialSort: SortingState): Table<T> {
  const data = useMemo(() => Array.from(rows), [rows]);
  const [sorting, setSorting] = useState<SortingState>(initialSort);
  return useReactTable({
    data,
    columns,
    state: { sorting },
    onSortingChange: setSorting,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
    getPaginationRowModel: getPaginationRowModel(),
    initialState: { pagination: { pageSize: PAGE_SIZE, pageIndex: 0 } },
  });
}

function ariaSort(direction: SortDirection | false): "ascending" | "descending" | "none" {
  if (direction === false) return "none";
  return direction === "asc" ? "ascending" : "descending";
}

function Pager<T>({ table }: { readonly table: Table<T> }) {
  if (table.getPageCount() <= 1) return null;
  return (
    <div className="pager">
      <button type="button" onClick={() => table.previousPage()} disabled={!table.getCanPreviousPage()}>
        Previous
      </button>
      <span>
        Page {table.getState().pagination.pageIndex + 1} of {table.getPageCount()}
      </span>
      <button type="button" onClick={() => table.nextPage()} disabled={!table.getCanNextPage()}>
        Next
      </button>
    </div>
  );
}

export function DataTable<T>({ table, label }: { readonly table: Table<T>; readonly label: string }) {
  return (
    <div className="table-wrap">
      <table aria-label={label}>
        <thead>
          {table.getHeaderGroups().map((group) => (
            <tr key={group.id}>
              {group.headers.map((header) => (
                <th key={header.id} aria-sort={ariaSort(header.column.getIsSorted())}>
                  <button type="button" className={`sort sort-${header.column.getIsSorted() || "none"}`} onClick={header.column.getToggleSortingHandler()}>
                    {flexRender(header.column.columnDef.header, header.getContext())}
                  </button>
                </th>
              ))}
            </tr>
          ))}
        </thead>
        <tbody>
          {table.getRowModel().rows.map((row) => (
            <tr key={row.id}>
              {row.getVisibleCells().map((cell) => (
                <td key={cell.id}>{flexRender(cell.column.columnDef.cell, cell.getContext())}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <Pager table={table} />
    </div>
  );
}
