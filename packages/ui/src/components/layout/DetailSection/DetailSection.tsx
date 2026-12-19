"use client";

import { clsx } from "clsx";
import { Children } from "react";

import { isDefined } from "../../../utilities/guards/isDefined";

import { detailSectionRecipe } from "./DetailSection.classes";
import { type DetailSectionProps } from "./types/DetailSectionProps";

const styles = detailSectionRecipe();

export const DetailSection = ({
  title,
  count,
  action,
  className,
  children,
  ref,
  ...props
}: DetailSectionProps) => (
  <section
    {...props}
    ref={ref}
    aria-label={title}
    data-has-content={Children.count(children) > 0 || undefined}
    className={clsx(styles.root, className)}
  >
    <header className={styles.header}>
      <div className={styles.title}>
        <span className={styles.titleText}>{title}</span>
        {isDefined(count) ? <span className={styles.count}>{count}</span> : null}
      </div>
      {action}
    </header>
    {children}
  </section>
);
