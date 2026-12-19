import { Fragment, type ComponentProps, type ReactNode } from "react";

import { AlertDialog, Button, IconLayoutList, IconPlus, Text, ViewBar } from "@repo/ui";

import { PageActions } from "@/lib/shell/page-actions";
import { usePanelOpening } from "@/lib/lists/record-list";
import { ConfirmDialog } from "../../dialogs/confirm-dialog";
import { RecordSidePanel } from "./record-side-panel";
import { SelectionBar } from "../../lists/controls/selection-bar";

/** The name of the view and how many records it holds, for the start of the view bar. */
export function ViewName({ name, count }: { name: string; count: ReactNode }) {
  return (
    <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
      <IconLayoutList size="var(--t-icon-size-md)" aria-hidden />
      <Text color="primary" weight="medium" render={<span />}>
        {name}
      </Text>
      <Text color="tertiary">{count}</Text>
    </div>
  );
}

/** The solid button at the end of the page header that adds a record. */
export function NewRecordButton({
  label,
  onClick,
  disabled,
}: {
  label: string;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <Button
      size="md"
      disabled={disabled}
      variant="solid"
      color="accent"
      startIcon={<IconPlus size="var(--t-icon-size-md)" />}
      onClick={onClick}
    >
      {label}
    </Button>
  );
}

/**
 * The frame of a module's list page: the header button, the view bar over the table, the bar for
 * ticked rows, the side panel for one record, and the question before anything is deleted. When
 * there is nothing to list, `empty` takes the place of all but the panel.
 */
export function RecordListLayout({
  actions,
  empty,
  lead,
  viewBar,
  children,
  selection,
  panel,
  confirm,
}: {
  /** Buttons for the page header, such as "New class". */
  actions?: ReactNode;
  /** Shown instead of the list while the module has no records. */
  empty?: ReactNode;
  /** Shown above the view bar while there are records, such as a summary of the whole list. */
  lead?: ReactNode;
  viewBar: ComponentProps<typeof ViewBar>;
  /** The table, or a message in its place. */
  children: ReactNode;
  /** The bar for ticked rows; leave out when the rows cannot be ticked. */
  selection?: ComponentProps<typeof SelectionBar>;
  panel: { open: boolean; label: string; content: ReactNode };
  /** A question to answer before something is done (deleting, voiding, discarding); leave out when there is none. */
  confirm?: ComponentProps<typeof ConfirmDialog>;
}) {
  const opening = usePanelOpening(panel.open);

  return (
    <div
      className={
        "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      {actions ? <PageActions>{actions}</PageActions> : null}

      {empty ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
          }
        >
          {empty}
        </div>
      ) : (
        <>
          {lead}
          <ViewBar {...viewBar} />
          <div
            className={
              "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
            }
          >
            {children}
            {selection ? <SelectionBar {...selection} /> : null}
          </div>
        </>
      )}

      <RecordSidePanel open={panel.open} label={panel.label}>
        <Fragment key={opening}>{panel.content}</Fragment>
      </RecordSidePanel>
      <AlertDialog.Presence>
        {confirm ? <ConfirmDialog key="confirmation" {...confirm} /> : null}
      </AlertDialog.Presence>
    </div>
  );
}
