"use client";

import { Input as InputPrimitive } from "@base-ui/react/input";
import { clsx } from "clsx";
import { use } from "react";

import { InputGroupContext } from "../InputGroup/internal/InputGroupContext";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../utilities/guards/isDefined";

import { inputRecipe } from "./Input.classes";
import { type InputProps } from "./types/InputProps";

const styles = inputRecipe();

export const Input = ({ size, className, ...props }: InputProps) => {
  const inputGroup = use(InputGroupContext);
  const resolvedSize = size ?? inputGroup?.size ?? "md";

  return (
    <InputPrimitive
      {...props}
      className={mergeClassNames(clsx(styles.input, styles[resolvedSize]), className)}
      data-grouped={isDefined(inputGroup) || undefined}
    />
  );
};
