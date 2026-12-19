"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type BoardCardProps } from "../types/BoardCardProps";

import { boardCardRecipe } from "./BoardCard.classes";

const styles = boardCardRecipe();

export const BoardCard = ({
  dragging = false,
  floating = false,
  interactive = false,
  className,
  render,
  ref,
  ...props
}: BoardCardProps) =>
  useRender({
    render,
    ref,
    props: {
      ...props,
      "data-dragging": dragging ? "" : undefined,
      "data-floating": floating ? "" : undefined,
      "data-interactive": interactive ? "" : undefined,
      className: clsx(styles.card, className),
    },
  });
