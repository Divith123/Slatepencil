"use client";

import { isString } from "../../../../utilities/guards/guards";
import { clsx } from "clsx";

import { IconInfoCircle } from "../../../../icons";
import { Banner } from "../../Banner/Banner";
import { OverflowingTextWithTooltip } from "../../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";

import { themeCssVariables } from "../../../../theme";
import { isRenderableSlot } from "../../../../utilities/guards/isRenderableSlot";

import { inlineBannerRecipe } from "../InlineBanner.classes";
import { type InlineBannerProps } from "../types/InlineBannerProps";

const styles = inlineBannerRecipe();

const DEFAULT_ICON = <IconInfoCircle size={themeCssVariables.icon.size.md} aria-hidden />;

export const InlineBannerComponent = ({
  children,
  layout = "standard",
  variant = "soft",
  placement = "standalone",
  icon = DEFAULT_ICON,
  className,
  ...props
}: InlineBannerProps) => {
  const isCompact = layout === "compact";
  const shouldTruncateText = !isCompact && isString(children);

  return (
    <Banner
      {...props}
      className={clsx(
        styles.banner,
        isCompact && styles.compact,
        placement === "embedded" && styles.embedded,
        className,
      )}
      variant={variant}
      data-layout={layout}
    >
      <div className={styles.bannerContent}>
        {isRenderableSlot(icon) && <span className={styles.icon}>{icon}</span>}
        <div className={styles.bannerText}>
          {shouldTruncateText ? (
            <OverflowingTextWithTooltip
              isFocusable
              text={<>{children}</>}
              tooltipContent={children}
            />
          ) : (
            children
          )}
        </div>
      </div>
    </Banner>
  );
};
