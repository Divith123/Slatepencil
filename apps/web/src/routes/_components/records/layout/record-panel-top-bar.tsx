import type { ReactNode } from "react";

import { Link } from "@/lib/nav";

import {
  Dropdown,
  IconDotsVertical,
  IconExpand,
  IconTrash,
  IconX,
  LightIconButton,
  SidePanel,
} from "@repo/ui";

/**
 * The top bar of a record's side panel: what the record is as a chip, a menu with its delete
 * action when the viewer may delete, and the close button.
 */
export function RecordPanelTopBar({
  chip,
  open,
  menu,
  onClose,
}: {
  chip: ReactNode;
  /** Where the record opens as a page of its own; leave out for a record that has none. */
  open?: { href: string; label: string };
  /** The delete menu. Leave out when the viewer may not delete, or the record cannot be deleted from here. */
  menu?: {
    /** Names the menu button: "Class options". */
    optionsLabel: string;
    /** The delete entry: "Delete class". */
    deleteLabel: string;
    onDelete: () => void;
  };
  onClose: () => void;
}) {
  return (
    <SidePanel.TopBar
      start={chip}
      end={
        <>
          {open ? (
            <LightIconButton
              size="sm"
              emphasis="subtle"
              aria-label={open.label}
              tooltip={open.label}
              render={<Link href={open.href} />}
            >
              <IconExpand />
            </LightIconButton>
          ) : null}
          {menu ? (
            <Dropdown.Root type="menu">
              <Dropdown.Trigger
                render={
                  <LightIconButton size="sm" emphasis="subtle" aria-label={menu.optionsLabel}>
                    <IconDotsVertical />
                  </LightIconButton>
                }
              />
              <Dropdown.Content align="end">
                <Dropdown.Section>
                  <Dropdown.ActionItem
                    color="danger"
                    startIcon={<IconTrash size="var(--t-icon-size-md)" />}
                    onClick={menu.onDelete}
                  >
                    {menu.deleteLabel}
                  </Dropdown.ActionItem>
                </Dropdown.Section>
              </Dropdown.Content>
            </Dropdown.Root>
          ) : null}
          <LightIconButton size="sm" emphasis="subtle" aria-label="Close panel" onClick={onClose}>
            <IconX />
          </LightIconButton>
        </>
      }
    />
  );
}
