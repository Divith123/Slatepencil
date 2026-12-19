"use client";

import { useEffect, useRef, type ComponentProps } from "react";

import { Input } from "../../Input/Input";

/** An input that takes the cursor, with its text selected, the moment it appears. */
export const InlineInput = (props: ComponentProps<typeof Input>) => {
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => {
    ref.current?.focus();
    ref.current?.select();
  }, []);

  return <Input {...props} ref={ref} />;
};
