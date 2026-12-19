"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type BoardColumnProps } from "../types/BoardColumnProps";

import { boardColumnRecipe } from "./BoardColumn.classes";

const styles = boardColumnRecipe();

export const BoardColumn = ({
  header,
  actions,
  footer,
  dropTarget = false,
  dropRefused = false,
  children,
  className,
  render,
  ref,
  ...props
}: BoardColumnProps) =>
  useRender({
    render,
    ref,
    props: {
      ...props,
      "data-drop-target": dropTarget ? "" : undefined,
      "data-drop-refused": dropRefused ? "" : undefined,
      className: clsx(styles.column, className),
      children: (
        <>
          <div className={styles.header}>
            <div className={styles.title}>{header}</div>
            {actions ? <div className={styles.actions}>{actions}</div> : null}
          </div>
          <div className={styles.body} data-column-body="">
            {children}
          </div>
          {footer ? <div className={styles.footer}>{footer}</div> : null}
        </>
      ),
    },
  });
