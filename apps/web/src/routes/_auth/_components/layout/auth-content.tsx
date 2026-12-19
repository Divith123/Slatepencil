import { cx } from "@repo/ui/class-names";
import type { ReactNode } from "react";
import { Card } from "@repo/ui";
import { Entrance } from "../../../_components/layout/entrance";
import { AuthBadge } from "../brand/auth-badge";
import { AuthTitle } from "./auth-title";

/**
 * The one card every auth screen is drawn in: the logo badge on the top edge, the title, the
 * form, then a note under it. Shared styles set the control sizes across auth screens.
 */
export function AuthContent({
  title,
  subtitle,
  note,
  children,
}: {
  title: string;
  subtitle?: ReactNode;
  note?: ReactNode;
  children?: ReactNode;
}) {
  const noteClass =
    "slatepencil-mt_4 slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-ai_center";
  const contentGap = subtitle ? "slatepencil-mt_4" : "slatepencil-mt_6";

  return (
    <Entrance
      trigger={title}
      className={
        "slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-ai_center"
      }
    >
      <div
        className={
          "auth-content slatepencil-pos_relative slatepencil-w_400px slatepencil-max-w_100% slatepencil-min-w_0px"
        }
      >
        <div
          className={
            "slatepencil-pos_absolute slatepencil-inset-x_0 slatepencil-top_0 slatepencil-z_1 slatepencil-d_flex slatepencil-jc_center slatepencil-trf_translateY(-50%)"
          }
        >
          <AuthBadge />
        </div>
        <Card.Root width="full" className={"auth-panel slatepencil-bx-sh_light"}>
          <Card.Content
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-p_6 slatepencil-pt_16 slatepencil-bg-c_background.secondary"
            }
          >
            <AuthTitle title={title} subtitle={subtitle} />
            <div className={cx("slatepencil-w_100% slatepencil-min-w_0px", contentGap)}>
              {children}
            </div>
            {note ? <div className={noteClass}>{note}</div> : null}
          </Card.Content>
        </Card.Root>
      </div>
    </Entrance>
  );
}
