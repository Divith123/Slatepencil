import { useEffect, useState } from "react";
import type { ComponentType } from "react";

import { StepFooter } from "../shared/step/step-footer";
import { StepLayout } from "../shared/step/step-layout";
import { loadRates, planPrice, type RateBook } from "../../_lib/rates";
import { promoCode } from "../../_lib/institution/validation";
import type { BillingCycle, PlanForm, PlanId } from "../types";
import { AuthField } from "../../../_auth/_components/fields/auth-field";
import {
  Callout,
  Heading,
  IconBook,
  IconLayoutDashboard,
  IconUserPlus,
  Input,
  Radio,
  SegmentedControl,
  Tag,
  TintedIconTile,
  Text,
} from "@repo/ui";

interface Plan {
  readonly id: PlanId;
  readonly name: string;
  readonly monthlyPrice: number;
  readonly summary: string;
  readonly icon: ComponentType<{ size?: number; className?: string }>;
  /** Palette hue for the identity tile's surface and glyph. */
  readonly color: "gray" | "pink" | "green";
  /** The trial pill from the Starter design; only plans that run a trial wear it. */
  readonly badge: boolean;
}

/** Three tiers because the product sells Free, Pro and Max. */
const PLANS: readonly [Plan, ...Plan[]] = [
  {
    id: "free",
    name: "Free",
    monthlyPrice: 0,
    summary: "One campus, core academics",
    icon: IconBook,
    color: "gray",
    badge: false,
  },
  {
    id: "pro",
    name: "Pro",
    monthlyPrice: 1,
    summary: "Campuses that run admissions",
    icon: IconUserPlus,
    color: "pink",
    badge: true,
  },
  {
    id: "max",
    name: "Max",
    monthlyPrice: 4,
    summary: "Trusts and multi-campus groups",
    icon: IconLayoutDashboard,
    color: "green",
    badge: true,
  },
];

const TRIAL_DAYS = 14;

function chargeDate() {
  const firstCharge = new Date(Date.now() + TRIAL_DAYS * 24 * 60 * 60 * 1000);
  return firstCharge.toLocaleDateString("en-US", {
    month: "long",
    day: "numeric",
    timeZone: "UTC",
  });
}

/** Annual billing is charged at eighty percent of the monthly seat price. */
function monthlyUsd(base: number, cycle: BillingCycle): number {
  if (cycle === "monthly") return base;
  return Math.round(base * 80) / 100;
}

interface StepTrialProps {
  plan: PlanForm;
  onPlanChange: (patch: Partial<PlanForm>) => void;
  currency: string;
  saving: boolean;
  saveError: string | null;
  onContinue: () => void;
}

export function StepTrial({
  plan: planForm,
  onPlanChange,
  currency,
  saving,
  saveError,
  onContinue,
}: StepTrialProps) {
  const [codeBlurred, setCodeBlurred] = useState(false);
  const [chargeOn] = useState(chargeDate);
  // undefined is still loading, null is a real failure to report.
  const [rates, setRates] = useState<RateBook | undefined>(undefined);

  useEffect(() => {
    let alive = true;
    void loadRates().then((book) => {
      if (alive) setRates(book);
    });
    return () => {
      alive = false;
    };
  }, []);

  const codeError = codeBlurred ? promoCode(planForm.promoCode) : null;
  const plan = PLANS.find((item) => item.id === planForm.planId) ?? PLANS[0];
  const ratesMissing = rates === null && currency !== "" && currency !== "USD";

  return (
    <StepLayout
      title="Choose your plan"
      subtitle={
        plan.id === "free" ? "Free for as long as you use it." : `No charge until ${chargeOn}.`
      }
      footer={
        <StepFooter
          loading={saving}
          continueLabel={
            plan.id === "free" ? "Continue with Free" : `Start ${TRIAL_DAYS}-day ${plan.name} trial`
          }
          disableContinue={saving || codeError !== null}
          onContinue={onContinue}
        />
      }
    >
      <SegmentedControl
        aria-label="Billing cycle"
        value={planForm.billingCycle}
        onValueChange={(value) => {
          if (value) onPlanChange({ billingCycle: value });
        }}
        options={[
          { value: "monthly", label: "Monthly" },
          {
            value: "annual",
            label: (
              <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1.5"}>
                Annual
                <Tag color="pink" weight="medium">
                  -20%
                </Tag>
              </span>
            ),
          },
        ]}
      />

      <Radio.Group
        aria-label="Plan"
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_3"
        }
        value={planForm.planId}
        onValueChange={(value) => {
          if (value) onPlanChange({ planId: value });
        }}
      >
        {PLANS.map((item) => (
          <Radio key={item.id} variant="card" value={item.id} aria-label={`${item.name} plan`}>
            <div
              className={
                "slatepencil-d_flex slatepencil-w_100% slatepencil-ai_center slatepencil-gap_3 slatepencil-pr_6"
              }
            >
              <TintedIconTile
                color={item.color}
                icon={<item.icon size={20} />}
                className={"slatepencil-w_32px slatepencil-h_32px slatepencil-flex-sh_0"}
              />
              <div
                className={
                  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
                }
              >
                <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
                  <Text weight="semi-bold" render={<span />}>
                    {item.name}
                  </Text>
                  {item.badge ? (
                    <Tag color="green" className={"slatepencil-flex-sh_0"}>
                      {TRIAL_DAYS}-day trial
                    </Tag>
                  ) : null}
                </div>
                <Text size="sm" color="secondary" render={<span />}>
                  {item.summary}
                </Text>
              </div>
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-flex-d_column slatepencil-ai_flex-end"
                }
              >
                <Heading level={3}>
                  {planPrice(
                    monthlyUsd(item.monthlyPrice, planForm.billingCycle),
                    currency,
                    rates ?? null,
                  )}
                </Heading>
                <Text size="sm" color="secondary" render={<span />}>
                  / seat / month
                </Text>
              </div>
            </div>
          </Radio>
        ))}
      </Radio.Group>

      {ratesMissing ? (
        <Text size="sm" color="warning" render={<span />} aria-live="polite">
          Live exchange rates are unavailable, so prices are shown in USD.
        </Text>
      ) : null}

      <AuthField id="promo-code" label="Promo code" error={codeError}>
        <Input
          id="promo-code"
          value={planForm.promoCode}
          onValueChange={(value) => onPlanChange({ promoCode: value })}
          onBlur={() => setCodeBlurred(true)}
          placeholder="Optional"
          aria-invalid={codeError ? true : undefined}
          aria-describedby={codeError ? "promo-code-error" : undefined}
        />
      </AuthField>

      {saveError ? <Callout variant="error" title={saveError} width="full" /> : null}
    </StepLayout>
  );
}
