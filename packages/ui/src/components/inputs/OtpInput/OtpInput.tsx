"use client";

import { OTPField } from "@base-ui/react/otp-field";
import { clsx } from "clsx";
import { useEffect, useRef } from "react";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { otpInputRecipe } from "./OtpInput.classes";
import { type OtpInputProps } from "./types/OtpInputProps";

const styles = otpInputRecipe();

export const OtpInput = ({
  value,
  onValueChange,
  length = 6,
  disabled = false,
  invalid = false,
  autoFocus = false,
  name,
  id,
  "aria-label": ariaLabel = "Verification code",
  className,
}: OtpInputProps) => {
  const cellCount = Math.max(Math.floor(length), 0);
  const firstCellRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (autoFocus) {
      firstCellRef.current?.focus();
    }
  }, [autoFocus]);

  return (
    <OTPField.Root
      id={id}
      name={name}
      length={cellCount}
      value={value}
      onValueChange={onValueChange}
      disabled={disabled}
      aria-label={ariaLabel}
      aria-invalid={invalid || undefined}
      className={mergeClassNames(clsx(styles.root), className)}
    >
      {Array.from({ length: cellCount }, (_, index) => (
        <OTPField.Input
          key={index}
          ref={index === 0 ? firstCellRef : undefined}
          className={styles.cell}
        />
      ))}
    </OTPField.Root>
  );
};
