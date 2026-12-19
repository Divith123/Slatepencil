"use client";

import { TableBody } from "./internal/TableBody";
import { TableCell } from "./internal/TableCell";
import { TableHeader } from "./internal/TableHeader";
import { TableRoot } from "./internal/TableRoot";
import { TableRow } from "./internal/TableRow";

export const Table = {
  Root: TableRoot,
  Body: TableBody,
  Row: TableRow,
  Header: TableHeader,
  Cell: TableCell,
};
