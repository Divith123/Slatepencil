import { ProgressBar, Text } from "@repo/ui";

import { useLoader } from "@/lib/loading/use-loader";

import { BrandLogo } from "../brand-logo";

function LogoLoader({ value }: { value: number }) {
  return (
    <output
      aria-busy="true"
      aria-label="Loading"
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_5"
      }
    >
      <BrandLogo className={"slatepencil-h_{spacing.12} slatepencil-w_auto"} />
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-w_calc({spacing.20}_*_3)"
        }
      >
        <ProgressBar
          value={value}
          size="sm"
          shape="rounded"
          barColor="var(--t-accent-accent9)"
          backgroundColor="var(--t-background-tertiary)"
          ariaLabel="Loading"
        />
        <Text size="md" color="tertiary" className={"slatepencil-ta_center"}>
          {value}%
        </Text>
      </div>
    </output>
  );
}

export function InlineLoader() {
  const { phase, value } = useLoader(true);
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-min-h_calc({spacing.20}_*_3) slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
      }
    >
      {phase === "hidden" ? null : <LogoLoader value={value} />}
    </div>
  );
}
