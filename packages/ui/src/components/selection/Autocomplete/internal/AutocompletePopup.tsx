"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";
import { isFunction } from "../../../../utilities/guards/guards";

import { useProvidedTextDirection } from "../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../../theme";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { autocompleteRecipe } from "../Autocomplete.classes";
import { type AutocompletePopupProps } from "../types/AutocompletePopupProps";

const styles = autocompleteRecipe();

export const AutocompletePopup = ({
  side = "bottom",
  align = "start",
  sideOffset = 8,
  alignOffset,
  anchor,
  collisionPadding,
  width,
  style,
  container,
  className,
  ...props
}: AutocompletePopupProps) => {
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();

  return (
    <AutocompletePrimitive.Portal
      container={container === undefined ? (themeContainer ?? undefined) : container}
    >
      <AutocompletePrimitive.Positioner
        dir={direction}
        side={side}
        align={align}
        sideOffset={sideOffset}
        alignOffset={alignOffset}
        anchor={anchor}
        collisionPadding={collisionPadding}
        className={styles.positioner}
      >
        <AutocompletePrimitive.Popup
          {...props}
          className={mergeClassNames(styles.popup, className)}
          style={(state) => ({
            width,
            minInlineSize: isDefined(width) ? 0 : undefined,
            ...(isFunction(style) ? style(state) : style),
          })}
        />
      </AutocompletePrimitive.Positioner>
    </AutocompletePrimitive.Portal>
  );
};
