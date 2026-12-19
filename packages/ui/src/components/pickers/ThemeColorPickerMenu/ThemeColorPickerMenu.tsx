"use client";

import { useState } from "react";

import { MAIN_COLOR_NAMES } from "../../../theme";
import { ColorSample } from "../../data-display/ColorSample/ColorSample";
import { Dropdown } from "../../navigation/Dropdown/Dropdown";
import { DEFAULT_COLOR_LABELS } from "../../navigation/MenuItem/internal/DefaultColorLabels";

import { type ThemeColorPickerMenuProps } from "./types/ThemeColorPickerMenuProps";

/** The content of a dropdown that lists the theme's named colours, with a search box. */
export const ThemeColorPickerMenu = ({
  selectedColor,
  onSelectColor,
  searchLabel = "Search colours",
}: ThemeColorPickerMenuProps) => {
  const [search, setSearch] = useState("");
  const query = search.trim().toLowerCase();
  const colorNames =
    query === ""
      ? MAIN_COLOR_NAMES
      : MAIN_COLOR_NAMES.filter(
          (colorName) =>
            colorName.toLowerCase().includes(query) ||
            (DEFAULT_COLOR_LABELS[colorName] ?? "").toLowerCase().includes(query),
        );

  return (
    <>
      <Dropdown.Search
        aria-label={searchLabel}
        placeholder={searchLabel}
        value={search}
        onValueChange={setSearch}
      />
      <Dropdown.Separator />
      <Dropdown.Section overflow="scroll">
        {colorNames.map((colorName) => (
          <Dropdown.OptionItem
            key={colorName}
            selected={colorName === selectedColor}
            onSelect={() => onSelectColor(colorName)}
            startIcon={<ColorSample colorName={colorName} />}
          >
            {DEFAULT_COLOR_LABELS[colorName]}
          </Dropdown.OptionItem>
        ))}
      </Dropdown.Section>
    </>
  );
};
