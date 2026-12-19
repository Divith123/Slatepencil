"use client";

import { clsx } from "clsx";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { isString } from "../../../utilities/guards/guards";
import { OverflowingTextWithTooltip } from "../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";

import { pageHeaderRecipe } from "./PageHeader.classes";
import { type PageHeaderProps } from "./types/PageHeaderProps";

const styles = pageHeaderRecipe();

export const PageHeader = ({
  title,
  icon: Icon,
  start,
  center,
  className,
  children,
  ...props
}: PageHeaderProps) => (
  <header
    {...props}
    data-has-center={isRenderableSlot(center) || undefined}
    className={clsx(styles.root, className)}
  >
    <div className={styles.identity}>
      {isRenderableSlot(start) && <div className={styles.start}>{start}</div>}
      {(Icon || isRenderableSlot(title)) && (
        <div data-tour="heading" className={styles.heading}>
          {Icon && (
            <span className={styles.icon}>
              <Icon aria-hidden />
            </span>
          )}
          {isRenderableSlot(title) && (
            <div className={styles.title}>
              {isString(title) ? <OverflowingTextWithTooltip text={title} /> : title}
            </div>
          )}
        </div>
      )}
    </div>
    {isRenderableSlot(center) && <div className={styles.center}>{center}</div>}
    {isRenderableSlot(children) && <div className={styles.actions}>{children}</div>}
  </header>
);
