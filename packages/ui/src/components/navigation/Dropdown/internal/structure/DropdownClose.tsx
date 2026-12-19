"use client";

import { Popover as PopoverPrimitive } from "@base-ui/react/popover";

import { LightIconButton } from "../../../../actions/LightIconButton/LightIconButton";
import { IconX } from "../../../../../icons";
import { isDefined } from "../../../../../utilities/guards/isDefined";

import { type DropdownCloseProps } from "../../types/structure/DropdownCloseProps";

export const DropdownClose = ({
  render,
  children,
  "aria-label": ariaLabel,
  ...props
}: DropdownCloseProps) => (
  <PopoverPrimitive.Close
    {...props}
    aria-label={ariaLabel}
    render={
      render ?? (
        <LightIconButton size="sm" aria-label={ariaLabel}>
          {children ?? <IconX />}
        </LightIconButton>
      )
    }
  >
    {isDefined(render) ? children : undefined}
  </PopoverPrimitive.Close>
);
