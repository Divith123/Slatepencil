import { useState } from "react";

import { Button, Callout, Checkbox, Field, Input } from "@repo/ui";

import {
  CARD_LIMITS,
  ZONE_DEFAULTS,
  zoneDefaultLabel,
  type ZoneDefault,
  type ZoneDto,
} from "@/lib/domain/cards";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useSaveAction } from "@/lib/ui/save-action";
import { addZone, saveZone, setZoneRetired } from "../../_lib/cards-api";

/**
 * A door, or a place, that cards can open. Closing it turns every card away there at once, which is
 * the quick way to shut a door to cards without touching a single card; opening it lets them back in.
 */
export function ZonePanel({
  zone,
  onDone,
  onClose,
}: {
  zone: ZoneDto | null;
  onDone: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState(zone?.name ?? "");
  const [defaultFor, setDefaultFor] = useState<ZoneDefault>(zone?.defaultFor ?? "none");
  const [open, setOpen] = useState(zone?.open ?? true);
  const { busy, error, run } = useSaveAction();

  return (
    <FormPanel
      title={zone ? "Door" : "Add a door"}
      submitLabel={zone ? "Save" : "Add door"}
      busy={busy}
      submitDisabled={name.trim() === ""}
      error={error}
      secondary={
        zone ? (
          <Button
            type="button"
            disabled={busy}
            onClick={() =>
              void run(
                () => setZoneRetired(zone.id, !zone.retired),
                "That could not be done.",
                onDone,
              )
            }
          >
            {zone.retired ? "Use again" : "Stop using"}
          </Button>
        ) : undefined
      }
      onSubmit={() =>
        void run(
          () =>
            zone
              ? saveZone(zone.id, { name: name.trim(), defaultFor, open })
              : addZone({ name: name.trim(), defaultFor, open }),
          "That door could not be saved.",
          onDone,
        )
      }
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="zone-name">Name</Field.Label>
          <Input
            id="zone-name"
            value={name}
            onValueChange={setName}
            maxLength={CARD_LIMITS.nameMax}
            placeholder="Main gate, Library, Lab"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="zone-default">Given to</Field.Label>
          <OptionSelect
            id="zone-default"
            value={defaultFor}
            options={ZONE_DEFAULTS.map((one) => ({
              value: one,
              label: zoneDefaultLabel(one, lower(terms.person.one)),
            }))}
            onChange={(next) => setDefaultFor((next as ZoneDefault | null) ?? "none")}
          />
        </Field.Root>
        <Checkbox size="md" variant="soft" checked={open} onCheckedChange={setOpen}>
          Open to cards
        </Checkbox>
        {!open ? (
          <Callout
            variant="warning"
            width="full"
            title="Every card is turned away here"
            description="While this door is closed to cards, nothing opens it, whatever the card. Open it again to let cards in."
          />
        ) : null}
      </div>
    </FormPanel>
  );
}
