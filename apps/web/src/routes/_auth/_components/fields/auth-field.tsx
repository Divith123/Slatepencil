import { cx } from "@repo/ui/class-names";
import type { ReactNode } from "react";
import { Field, Text, VisuallyHidden } from "@repo/ui";

export type FieldLayout = "vertical" | "horizontal";

/**
 * Horizontal labels sit in a fixed column left of the control, as the Pro
 * forms do. 192px because the widest label in the product ("Board /
 * University affiliation") measures 186px and anything past the column wraps
 * into an orphaned second line. Left-aligned, because right-aligning a
 * fixed-width column pushes short labels off the page's left margin and
 * gives every row a different starting edge; left-aligned, all labels start
 * on the same x as the headings above them.
 */
export const HORIZONTAL_LABEL =
  "sm:slatepencil-flex-d_row sm:slatepencil-ai_flex-start sm:slatepencil-gap_4";
export const LABEL_COLUMN = "slatepencil-flex-sh_0 slatepencil-pt_2 sm:slatepencil-w_192px";

export function AuthField({
  id,
  label,
  error,
  required,
  className,
  layout = "vertical",
  children,
}: {
  id: string;
  label: string;
  error?: string | null;
  required?: boolean;
  className?: string;
  layout?: FieldLayout;
  children: ReactNode;
}) {
  const horizontal = layout === "horizontal";

  return (
    <Field.Root
      className={cx(
        "slatepencil-pos_relative slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column",
        horizontal ? HORIZONTAL_LABEL : "",
        className ?? "",
      )}
      data-field={id}
    >
      <Field.Label htmlFor={id} className={horizontal ? LABEL_COLUMN : undefined}>
        {label}
        {required ? (
          <Text
            color="danger"
            render={<span />}

            aria-hidden="true"
          >
            {" *"}
          </Text>
        ) : null}
        {required ? <VisuallyHidden> (required)</VisuallyHidden> : null}
      </Field.Label>
      <div className={"slatepencil-min-w_0px slatepencil-flex_1"}>
        {children}
        {error ? (
          <Field.Error match id={`${id}-error`} role="alert">
            {error}
          </Field.Error>
        ) : null}
      </div>
    </Field.Root>
  );
}
