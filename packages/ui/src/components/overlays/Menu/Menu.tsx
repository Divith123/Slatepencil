"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { MenuCheckboxItem } from "./internal/items/MenuCheckboxItem";
import { MenuGroup } from "./internal/items/MenuGroup";
import { MenuGroupLabel } from "./internal/items/MenuGroupLabel";
import { MenuItem } from "./internal/items/MenuItem";
import { MenuPopup } from "./internal/popup/MenuPopup";
import { MenuRadioGroup } from "./internal/items/MenuRadioGroup";
import { MenuRadioItem } from "./internal/items/MenuRadioItem";
import { MenuSeparator } from "./internal/items/MenuSeparator";
import { MenuSubmenuRoot } from "./internal/popup/MenuSubmenuRoot";
import { MenuSubmenuTrigger } from "./internal/popup/MenuSubmenuTrigger";

export const Menu = {
  Root: MenuPrimitive.Root,
  Trigger: MenuPrimitive.Trigger,
  Popup: MenuPopup,
  Item: MenuItem,
  CheckboxItem: MenuCheckboxItem,
  RadioGroup: MenuRadioGroup,
  RadioItem: MenuRadioItem,
  Group: MenuGroup,
  GroupLabel: MenuGroupLabel,
  Separator: MenuSeparator,
  SubmenuRoot: MenuSubmenuRoot,
  SubmenuTrigger: MenuSubmenuTrigger,
};
