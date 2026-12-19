import { cx } from "@repo/ui/class-names";
import type { ReactNode } from "react";

/**
 * Full-viewport page on the theme's page background
 * (`--t-background-primary`). Content sits in the middle and the page, not
 * the content, owns the scroll so a short viewport never clips a field.
 * `backdrop` is decoration drawn behind the content; it stays put while the
 * content scrolls, and the screen clips it where it reaches past the page.
 */
export function Screen({
  children,
  width,
  backdrop,
}: {
  children: ReactNode;
  width?: string;
  backdrop?: ReactNode;
}) {
  return (
    <div
      className={
        "slatepencil-pos_relative slatepencil-h_100dvh slatepencil-w_100% slatepencil-ov_hidden slatepencil-bg-c_background.primary"
      }
    >
      {backdrop}
      <div
        className={
          "slatepencil-pos_relative slatepencil-d_flex slatepencil-h_100% slatepencil-w_100% slatepencil-flex-d_column slatepencil-ov-y_auto"
        }
      >
        <main
          className={
            "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ai_center slatepencil-jc_safe_center slatepencil-p_4 sm:slatepencil-p_10"
          }
        >
          <div
            className={cx(
              "slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column",
              width ?? "",
            )}
          >
            {children}
          </div>
        </main>
      </div>
    </div>
  );
}
