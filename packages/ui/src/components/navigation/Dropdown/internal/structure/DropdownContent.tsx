"use client";

import { useMergedRefs } from "@base-ui/utils/useMergedRefs";
import { isFunction } from "../../../../../utilities/guards/guards";
import { useRef, useState } from "react";

import { Popover } from "../../../../overlays/Popover/Popover";
import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../../../utilities/guards/isDefined";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownContentProps } from "../../types/structure/DropdownContentProps";
import { DropdownPageFocusEffect } from "../focus/DropdownPageFocusEffect";
import { DropdownSearchTargetEffect } from "../focus/DropdownSearchTargetEffect";
import { getDropdownFocusTarget } from "../focus/getDropdownFocusTarget";
import { getDropdownSearchTarget } from "../focus/getDropdownSearchTarget";
import { isUnhandledModifierShortcut } from "../keyboard/isUnhandledModifierShortcut";
import { useDropdownContext } from "../context/useDropdownContext";
import { useDropdownKeyboardNavigation } from "../keyboard/useDropdownKeyboardNavigation";

const styles = dropdownRecipe();

export const DropdownContent = ({
  side,
  align = "start",
  sideOffset = 0,
  alignOffset,
  anchor,
  container,
  keepMounted,
  width,
  className,
  style,
  children,
  initialFocus,
  onKeyDown,
  onInput,
  onClick,
  onMouseDown,
  onPointerDown,
  "aria-label": ariaLabel,
  "aria-labelledby": ariaLabelledBy,
  ref,
  ...props
}: DropdownContentProps) => {
  const {
    type,
    isSubmenu,
    setOpen,
    initialFocusEdge,
    focusOnOpen,
    triggerId,
    titleId,
    setSearchTargetId,
  } = useDropdownContext();
  const contentRef = useRef<HTMLDivElement>(null);
  const [content, setContent] = useState<HTMLDivElement | null>(null);
  const mergedRef = useMergedRefs(contentRef, ref, setContent);
  const handleNavigation = useDropdownKeyboardNavigation({
    type,
    isSubmenu,
    setOpen,
  });
  const defaultAriaLabelledBy = isDefined(ariaLabel) ? undefined : (titleId ?? triggerId);

  return (
    <>
      <Popover.Popup
        {...props}
        ref={mergedRef}
        side={side ?? (isSubmenu ? "inline-end" : "bottom")}
        align={align}
        sideOffset={sideOffset}
        alignOffset={alignOffset}
        anchor={anchor}
        container={container}
        keepMounted={keepMounted}
        role={type === "menu" ? "menu" : "dialog"}
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy ?? defaultAriaLabelledBy}
        data-dropdown-content=""
        data-type={type}
        className={mergeClassNames(styles.content, className)}
        style={(state) => ({
          width,
          ...(isFunction(style) ? style(state) : style),
        })}
        initialFocus={
          initialFocus ??
          (() => {
            if (!focusOnOpen) {
              return false;
            }

            if (!isDefined(contentRef.current)) {
              return true;
            }

            return getDropdownFocusTarget({
              content: contentRef.current,
              edge: initialFocusEdge,
              type,
            });
          })
        }
        onKeyDown={(event) => {
          onKeyDown?.(event);
          handleNavigation(event);

          if (!isUnhandledModifierShortcut(event)) {
            event.stopPropagation();
          }
        }}
        onInput={(event) => {
          onInput?.(event);
          setSearchTargetId(getDropdownSearchTarget(event.currentTarget)?.id);
        }}
        onClick={(event) => {
          event.stopPropagation();
          onClick?.(event);
        }}
        onMouseDown={(event) => {
          event.stopPropagation();
          onMouseDown?.(event);
        }}
        onPointerDown={(event) => {
          event.stopPropagation();
          onPointerDown?.(event);
        }}
      >
        {children}
      </Popover.Popup>
      <DropdownPageFocusEffect contentRef={contentRef} />
      <DropdownSearchTargetEffect content={content} />
    </>
  );
};
