"use client";

import { Input as InputPrimitive } from "@base-ui/react/input";
import { useMergedRefs } from "@base-ui/utils/useMergedRefs";
import { clsx } from "clsx";
import { type ChangeEvent, type CSSProperties, useLayoutEffect, useRef } from "react";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../utilities/guards/isDefined";

import { formatInlineBlockSize } from "./internal/formatInlineBlockSize";
import { resizeTextareaToContent } from "./internal/resizeTextareaToContent";
import { textareaRecipe } from "./Textarea.classes";
import { type TextareaProps } from "./types/TextareaProps";

const styles = textareaRecipe();

const TEXTAREA_RENDER_ELEMENT = <textarea />;

export const Textarea = ({
  size = "md",
  resize = "manual",
  maxRows,
  className,
  style,
  ref,
  render = TEXTAREA_RENDER_ELEMENT,
  onChange,
  value,
  rows,
  ...props
}: TextareaProps) => {
  const autoResize = resize === "auto";
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const mergedRef = useMergedRefs(ref, textareaRef);
  const isControlled = isDefined(value);
  const consumerBlockSize = style?.blockSize;

  useLayoutEffect(() => {
    const textarea = textareaRef.current;

    if (!isDefined(textarea)) {
      return;
    }

    if (!autoResize) {
      textarea.style.blockSize = formatInlineBlockSize(consumerBlockSize);
      return;
    }

    resizeTextareaToContent(textarea);
  }, [autoResize, value, maxRows, rows, consumerBlockSize]);

  const handleChange = (event: ChangeEvent<HTMLTextAreaElement>) => {
    // A controlled parent may reject the edit, so the layout effect measures the committed value instead.
    if (autoResize && !isControlled) {
      resizeTextareaToContent(event.currentTarget);
    }

    onChange?.(event);
  };

  const resolvedStyle = isDefined(maxRows)
    ? ({ ...style, "--tw-textarea-max-rows": maxRows } as CSSProperties)
    : style;

  // Base UI types its control for <input> but only reads currentTarget.value, so rendering a textarea through it is safe.
  const primitiveProps = {
    ...props,
    rows,
    onChange: handleChange,
  } as unknown as InputPrimitive.Props;

  return (
    <InputPrimitive
      {...primitiveProps}
      ref={mergedRef}
      render={render}
      value={value}
      className={mergeClassNames(clsx(styles.textarea, styles[size]), className)}
      style={resolvedStyle}
      data-auto-resize={autoResize || undefined}
    />
  );
};
