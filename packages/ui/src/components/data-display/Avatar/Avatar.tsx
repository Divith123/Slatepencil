"use client";

import { Avatar as AvatarPrimitive } from "@base-ui/react/avatar";
import { Button as ButtonPrimitive } from "@base-ui/react/button";
import BoringAvatar from "boring-avatars";
import { type CSSProperties } from "react";

import { THEME_LIGHT, useTheme } from "../../../theme";
import { displayP3ToHex } from "../../../utilities/color/utils/displayP3ToHex";
import { stringToThemeColorP3String } from "../../../utilities";
import { isDefined } from "../../../utilities/guards/isDefined";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { avatarRecipe } from "./Avatar.classes";
import { type AvatarProps } from "./types/AvatarProps";

const styles = avatarRecipe();

export const Avatar = ({
  src,
  name,
  colorSeed = name,
  size = "md",
  shape = "square",
  variant = "soft",
  icon,
  color,
  backgroundColor,
  borderColor,
  emphasis = "none",
  disabled = false,
  nativeButton = true,
  onClick,
  className,
  style,
  render,
  "aria-label": ariaLabel,
  ...props
}: AvatarProps) => {
  const theme = useTheme();
  const initial = name?.trim().charAt(0).toUpperCase();
  const fallbackColor = initial
    ? (color ??
      stringToThemeColorP3String({
        string: colorSeed ?? "",
        variant: 12,
        theme,
      }))
    : theme.font.color.tertiary;
  const fallbackBackground = initial
    ? (backgroundColor ??
      stringToThemeColorP3String({
        string: colorSeed ?? "",
        variant: variant === "outline" ? 5 : 4,
        theme,
      }))
    : theme.background.transparent.light;
  const fallbackBorder =
    borderColor ??
    (initial
      ? stringToThemeColorP3String({
          string: colorSeed ?? "",
          variant: 6,
          theme,
        })
      : undefined);
  const seed = colorSeed ?? name ?? "";
  // Unresolved CSS variables must use the same palette before hydration on both renders.
  const colors = (
    [
      [theme.accent.accent9, THEME_LIGHT.accent.accent9],
      [theme.color.orange9, THEME_LIGHT.color.orange9],
      [theme.color.green9, THEME_LIGHT.color.green9],
      [theme.color.purple9, THEME_LIGHT.color.purple9],
      [theme.color.yellow9, THEME_LIGHT.color.yellow9],
    ] as const
  ).map(([resolved, base]) => displayP3ToHex(resolved.startsWith("var(") ? base : resolved));
  const isInteractive = isDefined(onClick);
  const hasIcon = isDefined(icon) && typeof icon !== "boolean" && icon !== "";

  return (
    <AvatarPrimitive.Root
      {...props}
      onClick={onClick}
      aria-label={ariaLabel ?? (isInteractive ? name?.trim() || "Avatar" : undefined)}
      data-size={size}
      data-shape={shape}
      data-pulsing={emphasis === "pulsing" || undefined}
      data-ring={emphasis !== "none" || undefined}
      data-disabled={disabled || undefined}
      data-clickable={isInteractive || undefined}
      className={mergeClassNames(styles.root, className)}
      style={(state) =>
        ({
          "--tw-avatar-color": fallbackColor,
          "--tw-avatar-background": hasIcon
            ? "inherit"
            : state.imageLoadingStatus === "loaded"
              ? "none"
              : fallbackBackground,
          "--tw-avatar-border":
            variant === "outline" && state.imageLoadingStatus !== "loaded" && fallbackBorder
              ? `1px solid ${fallbackBorder}`
              : "none",
          ...(typeof style === "function" ? style(state) : style),
        }) as CSSProperties
      }
      render={
        isInteractive
          ? (rootProps, state) => (
              <ButtonPrimitive
                {...rootProps}
                disabled={disabled}
                nativeButton={nativeButton}
                render={
                  typeof render === "function"
                    ? (buttonProps) => render(buttonProps, state)
                    : render
                }
              />
            )
          : render
      }
    >
      {hasIcon ? (
        <span className={styles.icon} aria-hidden>
          {icon}
        </span>
      ) : (
        <>
          <AvatarPrimitive.Image src={src ?? undefined} alt="" className={styles.image} />
          <AvatarPrimitive.Fallback className={styles.fallback} aria-hidden>
            {seed ? (
              <BoringAvatar
                name={seed}
                variant="beam"
                colors={colors}
                size="100%"
                square={shape !== "circle"}
              />
            ) : (
              "-"
            )}
          </AvatarPrimitive.Fallback>
        </>
      )}
    </AvatarPrimitive.Root>
  );
};
