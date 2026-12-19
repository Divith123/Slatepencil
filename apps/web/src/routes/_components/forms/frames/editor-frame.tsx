import type { ReactNode } from "react";

import { Text } from "@repo/ui";

/**
 * The frame both editors share: the form, scrolling, and under it a bar with where the work stands
 * on the left and what can be done with it on the right. Enter in a field saves, as the bar's save
 * button does.
 */
export function EditorFrame({
  status,
  actions,
  onSubmit,
  children,
}: {
  status: string;
  actions: ReactNode;
  onSubmit: () => void;
  children: ReactNode;
}) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <form
        noValidate
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit();
        }}
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_5 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
        }
      >
        {children}
      </form>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-px_6 slatepencil-py_3 slatepencil-border-top-style_solid slatepencil-bd-t-w_default slatepencil-bd-c_border.color.light mdDown:slatepencil-px_4"
        }
      >
        <Text color="secondary">{status}</Text>
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
          {actions}
        </div>
      </div>
    </div>
  );
}
