import type { ReactNode } from "react";
import { Text } from "@repo/ui";

export function FooterNote({ children, size }: { children: ReactNode; size?: "sm" | "md" }) {
  return (
    <Text
      color="secondary"
      size={size}
      className={
        "slatepencil-d_block slatepencil-max-w_100% slatepencil-ta_center slatepencil-ov-wrap_normal! slatepencil-wb_normal! slatepencil-tw_balance"
      }
    >
      {children}
    </Text>
  );
}
