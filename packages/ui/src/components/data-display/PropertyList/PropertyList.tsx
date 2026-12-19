"use client";

import { clsx } from "clsx";
import { type CSSProperties, type ReactNode } from "react";

import { isDefined } from "../../../utilities/guards/isDefined";

import { propertyListRecipe } from "./PropertyList.classes";
import { type PropertyListRootProps, type PropertyProps } from "./types/PropertyListProps";

const styles = propertyListRecipe();

const PropertyListRoot = ({ className, ref, ...props }: PropertyListRootProps) => (
  <div {...props} ref={ref} className={clsx(styles.list, className)} />
);

const DEFAULT_LABEL_WIDTH = 90;

/** A button when the value can be edited, plain text when it cannot. */
const Display = ({
  onEdit,
  label,
  children,
}: {
  onEdit?: () => void;
  label: string;
  children: ReactNode;
}) =>
  onEdit ? (
    <button
      type="button"
      className={styles.display}
      data-editable=""
      aria-label={`Edit ${label}`}
      onClick={onEdit}
    >
      {children}
    </button>
  ) : (
    <div className={styles.display}>{children}</div>
  );

const Property = ({
  icon,
  label,
  labelWidth = DEFAULT_LABEL_WIDTH,
  children,
  placeholder = "Empty",
  onEdit,
  editing = false,
  editor,
  className,
  style,
  ref,
  ...props
}: PropertyProps) => {
  const empty =
    children === null || children === undefined || children === false || children === "";

  return (
    <div
      {...props}
      ref={ref}
      className={clsx(styles.property, className)}
      style={{ ...style, "--tw-property-label-width": `${labelWidth}px` } as CSSProperties}
    >
      <div className={styles.labelBlock}>
        {isDefined(icon) ? (
          <span className={styles.icon} aria-hidden>
            {icon}
          </span>
        ) : null}
        <span className={styles.label}>{label}</span>
      </div>
      <div className={styles.value}>
        {editing && isDefined(editor) ? (
          <div className={styles.editor}>{editor}</div>
        ) : (
          <Display onEdit={onEdit} label={label}>
            <span className={clsx(styles.content, empty && styles.placeholder)}>
              {empty ? placeholder : children}
            </span>
          </Display>
        )}
      </div>
    </div>
  );
};

export const PropertyList = { Root: PropertyListRoot, Property };
