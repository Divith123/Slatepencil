"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { getIconTileColorShades } from "./internal/getIconTileColorShades";
import { DEFAULT_THEME_COLOR_FALLBACK } from "../../../theme";

import { tintedIconTileRecipe } from "./TintedIconTile.classes";
import { type TintedIconTileProps } from "./types/TintedIconTileProps";

const styles = tintedIconTileRecipe();

export const TintedIconTile = ({
  icon,
  color = DEFAULT_THEME_COLOR_FALLBACK,
  className,
  style,
  render,
  ref,
  ...props
}: TintedIconTileProps) => {
  const colorShades = getIconTileColorShades(color);

  return useRender({
    render,
    ref,
    props: {
      ...props,
      className: clsx(styles.root, className),
      style: {
        backgroundColor: colorShades.backgroundColor,
        color: colorShades.iconColor,
        ...style,
      },
      children: <span aria-hidden="true">{icon}</span>,
    },
  });
};
