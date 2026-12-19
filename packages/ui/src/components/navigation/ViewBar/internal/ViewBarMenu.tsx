"use client";

import { LightButton } from "../../../actions/LightButton/LightButton";
import { Dropdown } from "../../Dropdown/Dropdown";

import { type ViewBarMenuProps } from "../types/ViewBarPickerProps";

/** A button in the view bar that opens a short list of actions. */
export const ViewBarMenu = ({ label, icon, items }: ViewBarMenuProps) => (
  <Dropdown.Root type="menu">
    <Dropdown.Trigger render={<LightButton startIcon={icon}>{label}</LightButton>} />
    <Dropdown.Content align="end">
      <Dropdown.Section>
        {items.map((item) => (
          <Dropdown.ActionItem key={item.id} startIcon={item.icon} onClick={item.onSelect}>
            {item.label}
          </Dropdown.ActionItem>
        ))}
      </Dropdown.Section>
    </Dropdown.Content>
  </Dropdown.Root>
);
