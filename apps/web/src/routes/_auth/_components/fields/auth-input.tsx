import { cx } from "@repo/ui/class-names";
import { useId, type InputHTMLAttributes, type ReactNode } from "react";
import { Field, Input } from "@repo/ui";

import { AUTH_CONTROL_CLASS } from "../../_lib/control-height";

type NativeInputProps = Omit<
  InputHTMLAttributes<HTMLInputElement>,
  "onChange" | "value" | "type" | "size"
>;

export interface AuthInputProps extends NativeInputProps {
  id?: string;
  value: string;
  onChange: (value: string) => void;
  type?: "text" | "email" | "password";
  label?: string;
  error?: string | null;
  invalid?: boolean;
  className?: string;
  /** Replaces the default auth control sizing on the control itself. */
  controlClassName?: string;
  children?: ReactNode;
}

export function AuthInput({
  id,
  value,
  onChange,
  type = "text",
  label,
  error,
  className,
  controlClassName,
  placeholder,
  name,
  autoComplete,
  autoFocus,
  invalid,
  children,
  ...rest
}: AuthInputProps) {
  const generatedId = useId();
  const fieldId = id ?? generatedId;
  const errorId = `${fieldId}-error`;
  const { defaultValue, ...inputProps } = rest;

  const shared = {
    ...inputProps,
    defaultValue: typeof defaultValue === "string" ? defaultValue : undefined,
    className: controlClassName ?? AUTH_CONTROL_CLASS,
    id: fieldId,
    name,
    placeholder,
    autoComplete,
    autoFocus,
    "aria-invalid": invalid || error ? true : undefined,
    "aria-describedby": error ? errorId : rest["aria-describedby"],
    value,
    onValueChange: (nextValue: string) => onChange(nextValue),
  };

  return (
    <Field.Root
      className={cx(
        "slatepencil-pos_relative slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column",
        className ?? "",
      )}
    >
      {label ? <Field.Label htmlFor={fieldId}>{label}</Field.Label> : null}
      {type === "password" ? <Input.Password {...shared} /> : <Input type={type} {...shared} />}
      {children}
      {error ? (
        <Field.Error match id={errorId} role="alert">
          {error}
        </Field.Error>
      ) : null}
    </Field.Root>
  );
}
