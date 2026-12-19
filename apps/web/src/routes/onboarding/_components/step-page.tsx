import { BrandLogo } from "../../_components/layout/brand-logo";
import { PageTourButton } from "../../_components/layout/page-tour-button";

import type { ReactNode } from "react";

import { IconChevronLeft, LightIconButton } from "@repo/ui";

/**
 * The wizard page, laid out as a header with the way back and the logo
 * lined up with the step column, and the step below it on the page background.
 */
export function StepPage({ onBack, children }: { onBack?: () => void; children: ReactNode }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-h_100dvh slatepencil-w_100% slatepencil-flex-d_column slatepencil-bg-c_background.primary"
      }
    >
      <header
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-ai_flex-start slatepencil-px_8 slatepencil-pt_8 slatepencil-pb_{borderWidths.default} smDown:slatepencil-px_4"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-jc_flex-end slatepencil-pr_1 smDown:slatepencil-flex_none"
          }
        >
          {onBack ? (
            <LightIconButton
              emphasis="subtle"
              size="sm"
              aria-label="Back"
              tooltip="Back"
              onClick={onBack}
            >
              <IconChevronLeft />
            </LightIconButton>
          ) : null}
        </div>
        <div
          className={
            "slatepencil-d_flex slatepencil-w_440px slatepencil-max-w_100% slatepencil-min-w_0px slatepencil-jc_flex-start smDown:slatepencil-w_auto"
          }
        >
          <BrandLogo
            priority
            className={"slatepencil-ms_-1 slatepencil-h_40px slatepencil-w_auto slatepencil-op_40%"}
          />
        </div>
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-jc_flex-end"
          }
        >
          <PageTourButton />
        </div>
      </header>
      <main
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ai_center slatepencil-ov-y_auto slatepencil-px_8 slatepencil-py_16 smDown:slatepencil-px_4 smDown:slatepencil-py_8"
        }
      >
        {children}
      </main>
    </div>
  );
}
