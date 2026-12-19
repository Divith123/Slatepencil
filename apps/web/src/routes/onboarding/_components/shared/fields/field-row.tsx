import { cx } from "@repo/ui/class-names";
import type { ReactNode } from "react";
import { Text } from "@repo/ui";
import {
  HORIZONTAL_LABEL,
  LABEL_COLUMN,
  type FieldLayout,
} from "../../../../_auth/_components/fields/auth-field";

interface FieldRowProps {
  id: string;
  label: string;
  required?: boolean;
  hint?: string;
  error?: string | null;
  warning?: string | null;
  layout?: FieldLayout;
  /** Keeps the legend for assistive tech when the heading already asks it. */
  labelHidden?: boolean;
  children: ReactNode;
}

/**
 * Groups a control under a semantic fieldset/legend for controls with no
 * single `label for=` target (radio groups, selects, switch rows), and keeps
 * the hint, warning and error beside the control they belong to.
 */
export function FieldRow({
  id,
  label,
  required,
  hint,
  error,
  warning,
  layout = "vertical",
  labelHidden = false,
  children,
}: FieldRowProps) {
  const message = error ?? warning ?? hint;
  const horizontal = layout === "horizontal";

  return (
    <fieldset
      className={cx(
        "slatepencil-m_0 slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-border-style_solid slatepencil-bd-w_0px slatepencil-p_0",
        horizontal ? HORIZONTAL_LABEL : "",
      )}
      data-field={id}
      aria-describedby={message ? `${id}-message` : undefined}
    >
      <legend
        className={
          labelHidden
            ? "slatepencil-pos_absolute slatepencil-w_1px slatepencil-h_1px slatepencil-p_0 slatepencil-m_-1px slatepencil-ov_hidden slatepencil-cp-path_inset(50%) slatepencil-white-space_nowrap slatepencil-bd-w_0"
            : horizontal
              ? LABEL_COLUMN
              : "slatepencil-p_0"
        }
      >
        <Text weight="semi-bold" render={<span />}>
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
        </Text>
      </legend>
      <div className={"slatepencil-min-w_0px slatepencil-flex_1"}>
        {children}
        {message && error ? (
          <Text
            color="danger"
            render={<span />}

            id={`${id}-message`}
            role="alert"
          >
            {message}
          </Text>
        ) : null}
        {message && !error ? (
          <Text size="sm" render={<span />} id={`${id}-message`}>
            {message}
          </Text>
        ) : null}
      </div>
    </fieldset>
  );
}
