"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { stateIconTileRecipe } from "./StateIconTile.classes";
import { type StateIconTileProps } from "./types/StateIconTileProps";

const styles = stateIconTileRecipe();

export const StateIconTile = ({
  icon,
  tone = "accent",
  className,
  render,
  ref,
  ...props
}: StateIconTileProps) =>
  useRender({
    render,
    ref,
    props: {
      ...props,
      "data-tone": tone,
      className: clsx(styles.root, className),
      children: <span aria-hidden="true">{icon}</span>,
    },
  });
