import { type BannerProps } from "../../Banner/types/BannerProps";

import { type InlineBannerLayout } from "./InlineBannerLayout";

export type InlineBannerProps = BannerProps & {
  layout?: InlineBannerLayout;
  /** `embedded` sits inside another surface, such as a panel, rather than on the page itself. */
  placement?: "standalone" | "embedded";
};
