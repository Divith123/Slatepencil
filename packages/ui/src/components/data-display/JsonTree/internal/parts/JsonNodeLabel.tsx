"use client";

import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { type IconComponent } from "../../../../../icons";
import { useTheme } from "../../../../../theme";
import { clsx } from "clsx";

import { jsonNodeLabelRecipe } from "./JsonNodeLabel.classes";

const styles = jsonNodeLabelRecipe();

export const JsonNodeLabel = ({
  label,
  Icon,
  highlighting,
}: {
  label: string;
  Icon: IconComponent;
  highlighting?: JsonNodeHighlighting | undefined;
}) => {
  const theme = useTheme();

  return (
    <span
      className={clsx(
        styles.labelContainer,
        highlighting === "pink" && styles.pink,
        highlighting === "red" && styles.red,
      )}
    >
      <Icon
        size={theme.icon.size.md}
        color={
          highlighting === "pink"
            ? theme.color.pink
            : highlighting === "red"
              ? theme.font.color.danger
              : theme.font.color.tertiary
        }
      />

      <span>{label}</span>
    </span>
  );
};
