"use client";

import { clsx } from "clsx";

import { IconSearch } from "../../../icons";
import { VisuallyHidden } from "../../accessibility/VisuallyHidden/VisuallyHidden";
import { Shortcut } from "../../typography/Shortcut/Shortcut";

import { searchTriggerRecipe } from "./SearchTrigger.classes";
import { type SearchTriggerProps } from "./types/SearchTriggerProps";

const styles = searchTriggerRecipe();

/** `aria-keyshortcuts` for a single key combination; `Mod` is Meta on a Mac and Control elsewhere. */
const keyShortcuts = (shortcut: SearchTriggerProps["shortcut"]) => {
  if (!shortcut || shortcut.some((part) => typeof part !== "string")) return undefined;
  const keys = shortcut as readonly string[];
  const combination = (mod: string) => keys.map((key) => (key === "Mod" ? mod : key)).join("+");
  return keys.includes("Mod")
    ? `${combination("Meta")} ${combination("Control")}`
    : combination("");
};

export const SearchTrigger = ({
  placeholder,
  shortcut,
  className,
  type = "button",
  ...props
}: SearchTriggerProps) => (
  <button
    aria-keyshortcuts={keyShortcuts(shortcut)}
    {...props}
    type={type}
    aria-haspopup="dialog"
    className={clsx(styles.root, className)}
  >
    <IconSearch aria-hidden className={styles.icon} />
    <span className={styles.label}>
      <VisuallyHidden>Search: </VisuallyHidden>
      {placeholder}
    </span>
    {shortcut && (
      <Shortcut shortcut={shortcut} visibility="desktop" aria-hidden className={styles.shortcut} />
    )}
  </button>
);
