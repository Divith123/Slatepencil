"use client";

import { LightButton } from "../../../actions/LightButton/LightButton";
import { Dropdown } from "../../Dropdown/Dropdown";

import { type ViewBarPickerProps } from "../types/ViewBarPickerProps";

/** A button in the view bar that opens a list to choose from: one option, or several. */
export const ViewBarPicker = (props: ViewBarPickerProps) => {
  const { label, icon, title, options, active = false } = props;

  return (
    <Dropdown.Root type="picker" multiple={props.multiple === true}>
      <Dropdown.Trigger
        render={
          <LightButton startIcon={icon} data-active={active || undefined}>
            {label}
          </LightButton>
        }
      />
      <Dropdown.Content align="end">
        <Dropdown.Header>
          <Dropdown.Title>{title}</Dropdown.Title>
        </Dropdown.Header>
        <Dropdown.Section>
          {options.map((option) => {
            const selected = props.multiple
              ? props.value.includes(option.id)
              : props.value === option.id;
            return (
              <Dropdown.OptionItem
                key={option.id}
                selected={selected}
                indicator={props.multiple ? "checkbox" : undefined}
                closeOnSelect={!props.multiple}
                onSelect={() =>
                  props.multiple
                    ? props.onValueChange(
                        selected
                          ? props.value.filter((id) => id !== option.id)
                          : [...props.value, option.id],
                      )
                    : props.onValueChange(option.id)
                }
              >
                {option.label}
              </Dropdown.OptionItem>
            );
          })}
        </Dropdown.Section>
      </Dropdown.Content>
    </Dropdown.Root>
  );
};
