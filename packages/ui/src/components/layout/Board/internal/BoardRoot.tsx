"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type BoardRootProps } from "../types/BoardRootProps";

import { boardRootRecipe } from "./BoardRoot.classes";

const styles = boardRootRecipe();

export const BoardRoot = ({ className, render, ref, ...props }: BoardRootProps) =>
  useRender({
    render,
    ref,
    props: { role: "group", ...props, className: clsx(styles.root, className) },
  });
