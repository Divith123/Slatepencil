"use client";

import { Switch as SwitchPrimitive } from "@base-ui/react/switch";
import { clsx } from "clsx";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { switchRecipe } from "./Switch.classes";
import { type SwitchProps } from "./types/SwitchProps";

const styles = switchRecipe();

export const Switch = ({ size = "md", className, children, ...props }: SwitchProps) => (
  <SwitchPrimitive.Root
    data-foley-change="switch"
    {...props}
    className={mergeClassNames(clsx(styles.root, styles[size]), className)}
  >
    <SwitchPrimitive.Thumb className={styles.thumb} />
    {children}
  </SwitchPrimitive.Root>
);
