import type { ComponentProps, ReactNode } from "react";

import { Button, Form, SidePanel, Text } from "@repo/ui";

import { RecordPanelTopBar } from "../../records/layout/record-panel-top-bar";

/**
 * A short form in the side panel: a title and close button on top, the fields in the middle, and
 * Cancel and the submit button at the bottom. Say why a submit was refused with `error`.
 */
export function FormPanel({
  title,
  submitLabel,
  busy,
  submitDisabled = false,
  error,
  menu,
  secondary,
  formLayout = "vertical",
  onSubmit,
  onClose,
  children,
}: {
  title: string;
  submitLabel: string;
  busy: boolean;
  submitDisabled?: boolean;
  error?: string | null;
  /** A menu in the top bar, such as one that removes the record being edited. */
  menu?: ComponentProps<typeof RecordPanelTopBar>["menu"];
  /** Another way to finish, shown beside the submit button, such as "Save draft". */
  secondary?: ReactNode;
  formLayout?: ComponentProps<typeof Form>["layout"];
  onSubmit: () => void;
  onClose: () => void;
  children: ReactNode;
}) {
  return (
    <Form
      layout={formLayout}
      onSubmit={() => {
        if (!busy && !submitDisabled) onSubmit();
      }}
      noValidate
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <RecordPanelTopBar
        chip={<Text weight="medium">{title}</Text>}
        menu={menu}
        onClose={onClose}
      />
      <SidePanel.Body>
        {children}
        {error ? (
          <div className={"slatepencil-px_3 slatepencil-pt_2"}>
            <Text color="danger" role="alert">
              {error}
            </Text>
          </div>
        ) : null}
      </SidePanel.Body>
      <SidePanel.Footer>
        <Button type="button" disabled={busy} onClick={onClose}>
          Cancel
        </Button>
        {secondary}
        <Button
          type="submit"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={submitDisabled}
        >
          {submitLabel}
        </Button>
      </SidePanel.Footer>
    </Form>
  );
}
