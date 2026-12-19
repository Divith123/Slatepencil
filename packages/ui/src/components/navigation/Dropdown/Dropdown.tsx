"use client";

import { type ReactElement } from "react";

import { DropdownActionItem } from "./internal/items/DropdownActionItem";
import { DropdownBack } from "./internal/structure/DropdownBack";
import { DropdownClose } from "./internal/structure/DropdownClose";
import { DropdownContent } from "./internal/structure/DropdownContent";
import { DropdownEmpty } from "./internal/structure/DropdownEmpty";
import { DropdownHeader } from "./internal/items/DropdownHeader";
import { DropdownLoading } from "./internal/structure/DropdownLoading";
import { DropdownOptionItem } from "./internal/items/DropdownOptionItem";
import { DropdownPage } from "./internal/structure/DropdownPage";
import { DropdownRoot as InternalDropdownRoot } from "./internal/structure/DropdownRoot";
import { DropdownSearch } from "./internal/structure/DropdownSearch";
import { DropdownSection } from "./internal/items/DropdownSection";
import { DropdownSeparator } from "./internal/items/DropdownSeparator";
import { DropdownSubmenu } from "./internal/items/DropdownSubmenu";
import { DropdownSubmenuTrigger } from "./internal/items/DropdownSubmenuTrigger";
import { DropdownTitle } from "./internal/items/DropdownTitle";
import { DropdownTrigger } from "./internal/structure/DropdownTrigger";
import { type DropdownRootProps } from "./types/structure/DropdownRootProps";

const DropdownRoot: (props: DropdownRootProps) => ReactElement = InternalDropdownRoot;

export const Dropdown = {
  Root: DropdownRoot,
  Trigger: DropdownTrigger,
  Content: DropdownContent,
  ActionItem: DropdownActionItem,
  OptionItem: DropdownOptionItem,
  Search: DropdownSearch,
  Header: DropdownHeader,
  Title: DropdownTitle,
  Close: DropdownClose,
  Page: DropdownPage,
  Back: DropdownBack,
  Submenu: DropdownSubmenu,
  SubmenuTrigger: DropdownSubmenuTrigger,
  Section: DropdownSection,
  Separator: DropdownSeparator,
  Loading: DropdownLoading,
  Empty: DropdownEmpty,
};
