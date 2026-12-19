"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { useMemo } from "react";

import { inputGroupRecipe } from "./InputGroup.classes";
import { InputGroupContext } from "./internal/InputGroupContext";
import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { type InputGroupProps } from "./types/InputGroupProps";

const styles = inputGroupRecipe();

export const InputGroup = ({
  size = "md",
  startElement,
  endElement,
  className,
  children,
  render,
  ref,
  ...props
}: InputGroupProps) => {
  const element = useRender({
    render,
    ref,
    props: {
      ...props,
      className: clsx(styles.root, styles[size], className),
      children: (
        <>
          {isRenderableSlot(startElement) && (
            <span className={styles.startElement}>{startElement}</span>
          )}
          {children}
          {isRenderableSlot(endElement) && <span className={styles.endElement}>{endElement}</span>}
        </>
      ),
    },
  });

  const contextValue = useMemo(() => ({ size }), [size]);

  return <InputGroupContext value={contextValue}>{element}</InputGroupContext>;
};
