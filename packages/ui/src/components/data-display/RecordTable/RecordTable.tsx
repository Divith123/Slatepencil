"use client";

import { RecordTableAddRow } from "./internal/RecordTableAddRow";
import {
  RecordTableCell,
  RecordTableFooterCell,
  RecordTableHeaderCell,
  RecordTableOpenChip,
  RecordTableSelectCell,
} from "./internal/RecordTableCells";
import { RecordTableGroupRow } from "./internal/RecordTableGroupRow";
import { RecordTableRoot } from "./internal/RecordTableRoot";
import {
  RecordTableFooterRow,
  RecordTableHeaderRow,
  RecordTableRow,
} from "./internal/RecordTableRows";

export const RecordTable = {
  Root: RecordTableRoot,
  HeaderRow: RecordTableHeaderRow,
  HeaderCell: RecordTableHeaderCell,
  Row: RecordTableRow,
  GroupRow: RecordTableGroupRow,
  Cell: RecordTableCell,
  SelectCell: RecordTableSelectCell,
  AddRow: RecordTableAddRow,
  FooterRow: RecordTableFooterRow,
  FooterCell: RecordTableFooterCell,
  OpenChip: RecordTableOpenChip,
};
