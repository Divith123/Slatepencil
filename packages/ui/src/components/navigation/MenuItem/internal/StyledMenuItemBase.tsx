"use client";

import { clsx } from "clsx";
import { type ComponentProps } from "react";

import { type MenuItemAccent } from "../types/MenuItemAccent";
import { type MenuItemButtonsVisibility } from "../types/MenuItemButtonsVisibility";

import { styledMenuItemBaseRecipe } from "./StyledMenuItemBase.classes";

const styles = styledMenuItemBaseRecipe();

type MenuItemBaseProps = {
  accent?: MenuItemAccent;
  hovered?: boolean;
  disabled?: boolean;
  focused?: boolean;
};

// The deprecated Linaria styled components forwarded refs and arbitrary native props, so the
// ports preserve that contract (`ref` is a plain prop in React 19).
type StyledStaticDivProps = ComponentProps<"div">;

const createStyledDiv = (classNameFromModule: string, displayName: string) => {
  const StyledDiv = ({ className, children, ...rest }: StyledStaticDivProps) => (
    <div className={clsx(classNameFromModule, className)} {...rest}>
      {children}
    </div>
  );

  StyledDiv.displayName = displayName;

  return StyledDiv;
};

export const StyledMenuItemLabel = createStyledDiv(styles.menuItemLabel, "StyledMenuItemLabel");

export const StyledMenuItemLeftContent = createStyledDiv(
  styles.menuItemLeftContent,
  "StyledMenuItemLeftContent",
);

export const StyledMenuItemRightContent = createStyledDiv(
  styles.menuItemRightContent,
  "StyledMenuItemRightContent",
);

export const StyledDraggableItem = createStyledDiv(styles.draggableItem, "StyledDraggableItem");

type HoverableMenuItemBaseProps = {
  buttonsVisibility?: MenuItemButtonsVisibility;
  cursor?: "drag" | "default";
} & MenuItemBaseProps;

type StyledHoverableMenuItemBaseElementProps = HoverableMenuItemBaseProps & ComponentProps<"div">;

export function StyledHoverableMenuItemBase({
  accent,
  hovered: _hovered,
  disabled,
  focused,
  buttonsVisibility,
  cursor,
  className,
  children,
  ...rest
}: StyledHoverableMenuItemBaseElementProps) {
  return (
    <div
      className={clsx(styles.hoverableMenuItemBase, className)}
      data-accent={accent}
      data-disabled={disabled || undefined}
      data-focused={focused || undefined}
      data-buttons-visibility={buttonsVisibility}
      data-cursor={cursor}
      {...rest}
    >
      {children}
    </div>
  );
}

export const StyledMenuItemContextualText = createStyledDiv(
  styles.menuItemContextualText,
  "StyledMenuItemContextualText",
);

export const StyledRightMenuItemContextualText = createStyledDiv(
  styles.rightMenuItemContextualText,
  "StyledRightMenuItemContextualText",
);
