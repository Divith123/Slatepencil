"use client";

import { Button as ButtonPrimitive } from "@base-ui/react/button";
import { clsx } from "clsx";
import { use } from "react";

import { Loader } from "../../feedback/Loader/Loader";
import { Shortcut } from "../../typography/Shortcut/Shortcut";
import { ButtonGroupContext } from "../ButtonGroup/internal/ButtonGroupContext";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../utilities/guards/isDefined";

import { buttonRecipe } from "./Button.classes";
import { type ButtonProps } from "./types/ButtonProps";

const styles = buttonRecipe();

export const Button = ({
  variant = "outline",
  color = "neutral",
  size = "md",
  corners = "rounded",
  width = "auto",
  loading = false,
  loadingPosition = "center",
  elevation = "flat",
  startIcon,
  endIcon,
  shortcut,
  shortcutJoinLabel,
  disabled = false,
  href,
  render,
  className,
  children,
  ...props
}: ButtonProps) => {
  const buttonGroup = use(ButtonGroupContext);
  const resolvedVariant = buttonGroup?.variant ?? variant;
  const resolvedColor = buttonGroup?.color ?? color;
  const resolvedSize = buttonGroup?.size ?? size;
  const isLink = isDefined(href);
  const linkProps = isLink ? { href } : undefined;
  const isCenterLoading = loading && loadingPosition === "center";
  const resolvedStartIcon = loading && loadingPosition === "start" ? <Loader /> : startIcon;
  const resolvedEndIcon = loading && loadingPosition === "end" ? <Loader /> : endIcon;

  return (
    <ButtonPrimitive
      {...props}
      {...linkProps}
      className={mergeClassNames(styles.button, className)}
      data-variant={resolvedVariant}
      data-color={resolvedColor}
      data-size={resolvedSize}
      data-corners={corners}
      data-width={width}
      data-loading={loading || undefined}
      data-elevation={elevation}
      aria-busy={loading ? "true" : props["aria-busy"]}
      disabled={disabled || loading}
      role={isLink ? "link" : undefined}
      nativeButton={!isLink && !isDefined(render)}
      render={
        render ??
        (isLink ? (anchorProps) => <a {...anchorProps}>{anchorProps.children}</a> : undefined)
      }
    >
      <span className={clsx(styles.content, isCenterLoading && styles.hidden)}>
        {isDefined(resolvedStartIcon) && (
          <span className={styles.icon} aria-hidden>
            {resolvedStartIcon}
          </span>
        )}
        {isDefined(children) && <span className={styles.label}>{children}</span>}
        {isDefined(resolvedEndIcon) && (
          <span className={styles.icon} aria-hidden>
            {resolvedEndIcon}
          </span>
        )}
        {isDefined(shortcut) && (
          <Shortcut
            shortcut={shortcut}
            sequenceJoinLabel={shortcutJoinLabel}
            variant="button"
            visibility="desktop"
            aria-hidden
          />
        )}
      </span>
      {isCenterLoading && (
        <span className={styles.loader} aria-hidden>
          <Loader />
        </span>
      )}
    </ButtonPrimitive>
  );
};
