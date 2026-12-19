"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type BoardCardOpenProps } from "../types/BoardCardOpenProps";

import { boardCardRecipe } from "./BoardCard.classes";

const styles = boardCardRecipe();

export const BoardCardOpen = ({ className, render, ref, ...props }: BoardCardOpenProps) =>
  useRender({
    render,
    ref,
    defaultTagName: "button",
    props: {
      type: "button" as const,
      ...props,
      className: clsx(styles.open, className),
    },
  });
