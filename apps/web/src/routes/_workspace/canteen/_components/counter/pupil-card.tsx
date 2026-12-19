import { Button, Callout, Heading, IconPlus, Tag, Text } from "@repo/ui";

import { SLOT_LABELS, type PupilDto } from "@/lib/domain/canteen";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import { DietTags } from "../diets/diet-tags";

/**
 * Who is at the counter: their name, what the wallet holds, what is left of the day's limit, and,
 * above all, what they must not eat. The warning is the first thing under the name and is never
 * collapsed or scrolled out of view while the basket is being filled.
 */
export function PupilCard({
  pupil,
  canWrite,
  onChange,
  onAddMoney,
}: {
  pupil: PupilDto;
  canWrite: boolean;
  onChange: () => void;
  onAddMoney: () => void;
}) {
  const terms = useTerms();
  const money = useMoney();
  const limitLeft =
    pupil.dailyLimit === null ? null : Math.max(0, pupil.dailyLimit - pupil.spentToday);
  const careful = pupil.allergens.length > 0 || pupil.diets.length > 0;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3 slatepencil-bd-w_default slatepencil-border-style_solid slatepencil-bd-c_border.color.light slatepencil-bdr_md"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2"
        }
      >
        <div className={"slatepencil-min-w_0px"}>
          <Heading level={2} size="md">
            {pupil.name}
          </Heading>
          <Text color="tertiary">
            {[pupil.admissionNumber, pupil.className].filter(Boolean).join(" · ")}
          </Text>
        </div>
        <Button size="sm" onClick={onChange}>
          {`Change ${lower(terms.person.one)}`}
        </Button>
      </div>

      {careful ? (
        <Callout
          variant="error"
          width="full"
          title="Check before serving"
          description={`Dishes that do not suit ${pupil.name} cannot be sold to them.`}
        />
      ) : null}
      {careful ? (
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1"}>
          <DietTags allergens={pupil.allergens} diets={pupil.diets} />
        </div>
      ) : null}

      <div
        className={
          "slatepencil-d_flex slatepencil-ai_flex-end slatepencil-jc_space-between slatepencil-gap_2"
        }
      >
        <div>
          <Text color="tertiary">Wallet</Text>
          <Heading level={3} size="lg">
            {money(pupil.balance)}
          </Heading>
          {limitLeft !== null ? (
            <Text color="tertiary">{`${money(limitLeft)} left to spend today`}</Text>
          ) : null}
        </div>
        {canWrite ? (
          <Button
            size="sm"
            variant="solid"
            color="accent"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={onAddMoney}
          >
            Add money
          </Button>
        ) : null}
      </div>

      {pupil.coveredToday.length > 0 ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_1"
          }
        >
          <Text color="tertiary">Already paid for by a plan today:</Text>
          {pupil.coveredToday.map((slot) => (
            <Tag key={slot} color="green" weight="medium">
              {SLOT_LABELS[slot]}
            </Tag>
          ))}
        </div>
      ) : null}
    </div>
  );
}
