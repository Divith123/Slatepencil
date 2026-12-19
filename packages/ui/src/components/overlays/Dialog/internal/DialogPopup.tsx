"use client";

import { Dialog as DialogPrimitive } from "@base-ui/react/dialog";
import { isBoolean } from "../../../../utilities/guards/guards";

import { useProvidedTextDirection } from "../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../../theme";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type DialogPopupProps } from "../types/DialogPopupProps";

const styles = dialogRecipe();

export const DialogPopup = ({
  size = "md",
  container,
  keepMounted,
  backdrop = true,
  viewportProps,
  className,
  ...props
}: DialogPopupProps) => {
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();
  const backdropProps = isBoolean(backdrop) ? {} : backdrop;

  return (
    <DialogPrimitive.Portal
      container={container === undefined ? (themeContainer ?? undefined) : container}
      keepMounted={keepMounted}
    >
      {backdrop !== false && (
        <DialogPrimitive.Backdrop
          {...backdropProps}
          className={mergeClassNames(styles.backdrop, backdropProps.className)}
        />
      )}
      <DialogPrimitive.Viewport
        dir={direction}
        data-backdrop-hidden={backdrop === false}
        {...viewportProps}
        className={mergeClassNames(styles.viewport, viewportProps?.className)}
      >
        <DialogPrimitive.Popup
          data-foley-enter="rise"
          data-foley-exit="drop"
          {...props}
          data-size={size}
          className={mergeClassNames(styles.popup, className)}
        />
      </DialogPrimitive.Viewport>
    </DialogPrimitive.Portal>
  );
};
