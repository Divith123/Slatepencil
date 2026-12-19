"use client";

import { clsx } from "clsx";
import { type ReactNode } from "react";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { listItemRecipe } from "../../navigation/ListItem/ListItem.classes";
import { type ListItemProps } from "../../navigation/ListItem/types/ListItemProps";

const listItemStyles = listItemRecipe();

type OptionItemPartsProps = Pick<
  ListItemProps,
  "startIcon" | "endIcon" | "description" | "descriptionPlacement"
> & {
  /** The option's text, inside the element the list needs (Select reads it as the chosen value). */
  children: ReactNode;
};

/** The inside of an option row in a Select or Autocomplete list, laid out as a ListItem. */
export const OptionItemParts = ({
  children,
  startIcon,
  endIcon,
  description,
  descriptionPlacement = "inline",
}: OptionItemPartsProps) => (
  <>
    {isRenderableSlot(startIcon) && (
      <div className={listItemStyles.startIcon} aria-hidden>
        {startIcon}
      </div>
    )}
    <div className={listItemStyles.label}>
      {children}
      {isRenderableSlot(description) && descriptionPlacement === "inline" && (
        <div className={clsx(listItemStyles.description, listItemStyles.inlineDescription)}>
          {description}
        </div>
      )}
    </div>
    {isRenderableSlot(description) && descriptionPlacement === "end" && (
      <div className={clsx(listItemStyles.description, listItemStyles.endDescription)}>
        {description}
      </div>
    )}
    {isRenderableSlot(endIcon) && (
      <div className={listItemStyles.endIcon} aria-hidden>
        {endIcon}
      </div>
    )}
  </>
);
