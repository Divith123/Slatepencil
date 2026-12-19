"use client";

import { isNonEmptyString } from "../../../utilities/guards/guards";
import { isDefined } from "../../../utilities/guards/isDefined";
import { clsx } from "clsx";
import { useState } from "react";
import { type CalloutProps } from "./types/CalloutProps";
import { type CalloutVariant } from "./types/CalloutVariant";

import { IconHelp, IconX } from "../../../icons";
import { Button } from "../../actions/Button/Button";
import { LightButton } from "../../actions/LightButton/LightButton";

import { calloutRecipe } from "./Callout.classes";

const styles = calloutRecipe();

const CALLOUT_CONTAINER_VARIANT_CLASS_NAMES: Record<CalloutVariant, string> = {
  info: styles.containerInfo,
  warning: styles.containerWarning,
  error: styles.containerError,
  neutral: styles.containerNeutral,
  success: styles.containerSuccess,
};

const CALLOUT_ICON_VARIANT_CLASS_NAMES: Record<CalloutVariant, string> = {
  info: styles.iconContainerInfo,
  warning: styles.iconContainerWarning,
  error: styles.iconContainerError,
  neutral: styles.iconContainerNeutral,
  success: styles.iconContainerSuccess,
};

export const Callout = ({
  variant,
  title,
  description,
  width = "auto",
  Icon = IconHelp,
  action,
  closeLabel = "Close",
  onClose,
}: CalloutProps) => {
  const [isVisible, setIsVisible] = useState(true);

  const handleClose = () => {
    if (!isDefined(onClose)) {
      return;
    }

    setIsVisible(false);
    onClose();
  };

  if (!isVisible) {
    return null;
  }

  return (
    <div
      className={clsx(
        styles.container,
        CALLOUT_CONTAINER_VARIANT_CLASS_NAMES[variant],
        width === "full" && styles.containerFullWidth,
      )}
    >
      <div className={styles.header}>
        <div className={clsx(styles.iconContainer, CALLOUT_ICON_VARIANT_CLASS_NAMES[variant])}>
          <Icon size={16} />
        </div>
        <div className={styles.title}>{title}</div>
        {isDefined(onClose) && (
          <Button
            startIcon={<IconX />}
            className={styles.closeButton}
            variant="ghost"
            size="sm"
            aria-label={closeLabel}
            onClick={handleClose}
          />
        )}
      </div>
      {isNonEmptyString(description) && (
        <div
          className={clsx(
            styles.descriptionWrapper,
            isDefined(action) && styles.descriptionWrapperWithAction,
          )}
        >
          <div className={styles.description}>{description}</div>
        </div>
      )}
      {isDefined(action) && (
        <div className={styles.footer}>
          <LightButton type="button" onClick={action.onClick}>
            {action.label}
          </LightButton>
        </div>
      )}
    </div>
  );
};
