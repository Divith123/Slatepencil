import type { ReactNode } from "react";

import { Dropdown, IconDotsVertical, LightIconButton } from "@repo/ui";

export interface RowAction {
  id: string;
  label: string;
  icon: ReactNode;
  danger?: boolean;
  onSelect: () => void;
}

/**
 * The menu at the end of a row in a record panel. It shows when the row is hovered or has focus
 * (put the class `group` on the row), and always on a phone, where there is no hover.
 */
export function RowActionsMenu({ label, actions }: { label: string; actions: RowAction[] }) {
  return (
    <div
      className={
        "slatepencil-flex-sh_0 slatepencil-op_0% slatepencil-trs-prop_opacity slatepencil-trs-tmf_outPractical slatepencil-trs-dur_short [&:is(:where(.group):focus-within_*)]:slatepencil-op_100% [@media_(hover:_hover)]:[&:is(:where(.group):hover_*)]:slatepencil-op_100% mdDown:slatepencil-op_100%"
      }
    >
      <Dropdown.Root type="menu">
        <Dropdown.Trigger
          render={
            <LightIconButton size="sm" emphasis="subtle" aria-label={label}>
              <IconDotsVertical />
            </LightIconButton>
          }
        />
        <Dropdown.Content align="end">
          <Dropdown.Section>
            {actions.map((action) => (
              <Dropdown.ActionItem
                key={action.id}
                color={action.danger ? "danger" : undefined}
                startIcon={action.icon}
                onClick={action.onSelect}
              >
                {action.label}
              </Dropdown.ActionItem>
            ))}
          </Dropdown.Section>
        </Dropdown.Content>
      </Dropdown.Root>
    </div>
  );
}
