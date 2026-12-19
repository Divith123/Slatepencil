import { useMemo, useState } from "react";

type SortValue = string | number | null;

const collator = new Intl.Collator("en", { numeric: true, sensitivity: "base" });

/**
 * Puts a list that is already in memory in the order a column's heading asked for. The sort is a
 * column's key, with a leading "-" for descending. Empty values go last either way round, and
 * rows that tie keep the order they came in. A key nobody knows leaves the list as it was.
 */
export function sortRows<Row>(
  rows: readonly Row[],
  sort: string,
  values: Readonly<Record<string, (row: Row) => SortValue>>,
): Row[] {
  const descending = sort.startsWith("-");
  const read = values[descending ? sort.slice(1) : sort];
  if (!read) return [...rows];
  const sign = descending ? -1 : 1;
  return rows
    .map((row, at) => ({ row, at, value: read(row) }))
    .toSorted((a, b) => {
      if (a.value === null || a.value === "")
        return b.value === null || b.value === "" ? a.at - b.at : 1;
      if (b.value === null || b.value === "") return -1;
      const order =
        typeof a.value === "number" && typeof b.value === "number"
          ? a.value - b.value
          : collator.compare(String(a.value), String(b.value));
      return order === 0 ? a.at - b.at : order * sign;
    })
    .map((item) => item.row);
}

/**
 * Sorting for a table whose rows are all on the page already. Hand the result's `rows` and
 * `sorting` to the table; the keys are the columns' `sortKey`s.
 */
export function useLocalSort<Row>(
  rows: readonly Row[],
  values: Readonly<Record<string, (row: Row) => SortValue>>,
  defaultSort: string,
) {
  const [sort, setSort] = useState(defaultSort);
  const sorted = useMemo(() => sortRows(rows, sort, values), [rows, sort, values]);
  return { rows: sorted, sorting: { sort, defaultSort, onSortChange: setSort } };
}
