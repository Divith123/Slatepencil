import { useEffect, useState } from "react";

import { Checkbox, DatePicker, Field, Input, SegmentedControl, Text } from "@repo/ui";

import {
  CARD_LIMITS,
  givenTo,
  lastDayOfCard,
  type HolderDto,
  type HolderKind,
  type TemplateDto,
  type ZoneDto,
} from "@/lib/domain/cards";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useDateOrder, useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { fetchTemplates, fetchZones, findHolders, issueCard } from "../../_lib/cards-api";
import { useLookup } from "@/lib/lists/lookup";

const NONE: HolderDto[] = [];

/**
 * Making a card: find who it is for, choose the template, and say which doors besides the usual
 * ones it opens. It says what the card will be good until before it is made. Someone who already
 * holds a card in force cannot be chosen; their card is replaced instead.
 */
export function IssuePanel({
  today,
  onDone,
  onClose,
}: {
  today: string;
  onDone: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const dateOrder = useDateOrder();
  const [kind, setKind] = useState<HolderKind>("student");
  const [search, setSearch] = useState("");
  const found = useLookup(search, findHolders, NONE, search.trim().length >= CARD_LIMITS.lookupMin);
  const [holderId, setHolderId] = useState<string | null>(null);
  const [templates, setTemplates] = useState<TemplateDto[]>([]);
  const [zones, setZones] = useState<ZoneDto[]>([]);
  const [templateId, setTemplateId] = useState<string | null>(null);
  const [from, setFrom] = useState<string | null>(today || null);
  const [extra, setExtra] = useState<string[]>([]);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([fetchTemplates(false), fetchZones(false)])
      .then(([nextTemplates, nextZones]) => {
        setTemplates(nextTemplates);
        setZones(nextZones);
      })
      .catch(() => setError("The templates and doors could not be loaded."));
  }, []);

  const holders = found.filter((one) => one.kind === kind);
  const holder = holders.find((one) => one.id === holderId) ?? null;
  const fitting = templates.filter((one) => one.holder === kind);
  const template = fitting.find((one) => one.id === templateId) ?? null;
  const usual = zones.filter((zone) => givenTo(zone.defaultFor, kind));
  const optional = zones.filter((zone) => !givenTo(zone.defaultFor, kind));
  const until = template && from ? lastDayOfCard(from, template.validMonths) : null;

  async function save() {
    if (!holder || !template || !from) return;
    await runBusy(async () => {
      setError(null);
      try {
        await issueCard({
          holderKind: kind,
          holderId: holder.id,
          templateId: template.id,
          validFrom: from,
          zoneIds: extra,
        });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That card could not be made.");
      }
    });
  }

  return (
    <FormPanel
      title="Issue a card"
      submitLabel="Issue the card"
      busy={busy}
      submitDisabled={!holder || holder.card !== null || !template || !from}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <SegmentedControl
          aria-label="Whose card"
          value={kind}
          onValueChange={(next) => {
            setKind(next === "staff" ? "staff" : "student");
            setHolderId(null);
            setTemplateId(null);
          }}
          options={[
            { value: "student", label: terms.person.one },
            { value: "staff", label: "Staff" },
          ]}
        />
        <Field.Root>
          <Field.Label htmlFor="card-find">
            {kind === "student" ? `Find ${lower(terms.person.one)}` : "Find a member of staff"}
          </Field.Label>
          <Input
            id="card-find"
            value={search}
            onValueChange={setSearch}
            maxLength={80}
            placeholder="Name or number"
          />
        </Field.Root>
        <OptionSelect
          label="Who the card is for"
          value={holderId}
          placeholder="Choose from the matches"
          options={holders.map((one) => ({
            value: one.id,
            label: [one.name, one.number, one.group, one.card ? `has ${one.card.label}` : ""]
              .filter(Boolean)
              .join(" · "),
            disabled: one.card !== null,
          }))}
          onChange={setHolderId}
        />
        {holder?.card ? (
          <Text color="danger" role="alert">
            {`${holder.name} already holds ${holder.card.label}. Replace that card instead.`}
          </Text>
        ) : null}

        <Field.Root>
          <Field.Label htmlFor="card-template">Template</Field.Label>
          <OptionSelect
            id="card-template"
            value={templateId}
            placeholder="Choose a template"
            options={fitting.map((one) => ({
              value: one.id,
              label: `${one.name}, ${one.validMonths} ${one.validMonths === 1 ? "month" : "months"}`,
            }))}
            onChange={setTemplateId}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>First day</Field.Label>
          <DatePicker
            aria-label="First day of the card"
            value={from}
            dateFormat={dateOrder}
            clear="none"
            onChange={setFrom}
          />
          {until ? <Text color="tertiary">{`Good until ${formatDate(until)}.`}</Text> : null}
        </Field.Root>

        <Field.Root>
          <Field.Label>Opens</Field.Label>
          <Text color="tertiary">
            {usual.length === 0
              ? "No door by default."
              : `Always: ${usual.map((zone) => zone.name).join(", ")}.`}
          </Text>
          {optional.length > 0 ? (
            <Checkbox.Group
              aria-label="Other doors it opens"
              options={optional.map((zone) => ({ value: zone.id, label: zone.name }))}
              value={extra}
              onValueChange={setExtra}
            />
          ) : null}
        </Field.Root>
      </div>
    </FormPanel>
  );
}
