import type { ComponentProps } from "react";

import { Button, useIsMobile } from "@repo/ui";

/**
 * The main button at the end of a page's header. On a phone the header has room for the page's
 * name or the button's long label but not both, so there it shows `short`; the name that
 * assistive technology reads is always the full label.
 */
export function HeaderAction({
  label,
  short,
  ...props
}: Omit<ComponentProps<typeof Button>, "children" | "size" | "variant" | "color" | "aria-label"> & {
  label: string;
  short: string;
}) {
  const compact = useIsMobile();

  return (
    <Button variant="solid" color="accent" aria-label={label} {...props}>
      {compact ? short : label}
    </Button>
  );
}
