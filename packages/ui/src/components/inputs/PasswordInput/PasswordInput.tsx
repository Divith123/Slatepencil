"use client";

import { useState } from "react";

import { IconEye, IconEyeOff } from "../../../icons";
import { Input } from "../Input/Input";
import { InputGroup } from "../InputGroup/InputGroup";
import { type InputProps } from "../Input/types/InputProps";

import { passwordInputRecipe } from "./PasswordInput.classes";

const styles = passwordInputRecipe();

export type PasswordInputProps = Omit<InputProps, "type" | "className"> & {
  className?: string;
  /** `never` leaves out the reveal/hide toggle inside the field. */
  reveal?: "toggle" | "never";
};

export const PasswordInput = ({
  reveal = "toggle",
  size,
  className,
  ...props
}: PasswordInputProps) => {
  const [visible, setVisible] = useState(false);

  const input = <Input {...props} size={size} type={visible ? "text" : "password"} />;

  if (reveal === "never") return input;

  return (
    <InputGroup
      size={size}
      className={className}
      endElement={
        <button
          type="button"
          className={styles.toggle}
          aria-label={visible ? "Hide password" : "Show password"}
          aria-pressed={visible}
          onClick={() => setVisible((current) => !current)}
        >
          {visible ? <IconEyeOff size={14} /> : <IconEye size={14} />}
        </button>
      }
    >
      {input}
    </InputGroup>
  );
};
