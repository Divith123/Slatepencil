import { IconGoogle, IconMicrosoft } from "@repo/ui";

type BrandKey = "google" | "microsoft";

const BRAND_MARK = { google: IconGoogle, microsoft: IconMicrosoft } satisfies Record<
  BrandKey,
  unknown
>;

export interface BrandIconProps {
  brand: BrandKey;
  size?: number;
}

/** The provider's own mark in full colour, from the brand icons @repo/ui ships. The button's text
 *  names the provider, so the mark is hidden from screen readers. */
export function BrandIcon({ brand, size = 16 }: BrandIconProps) {
  const Mark = BRAND_MARK[brand];
  return (
    <span aria-hidden="true" className={"slatepencil-d_inline-flex slatepencil-flex-sh_0"}>
      <Mark size={size} />
    </span>
  );
}
