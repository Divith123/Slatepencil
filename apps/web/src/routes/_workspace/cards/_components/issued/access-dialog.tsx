import { useEffect, useState } from "react";

import { Button, Checkbox, Dialog, Text } from "@repo/ui";

import { describeWindow, type TimeWindow } from "@/lib/domain/calendar";
import type { CredentialDto, ZoneDto } from "@/lib/domain/cards";

import { NO_LIMITS, WindowEditor } from "@/routes/_components/forms/fields/window-editor";
import { useFormatDate } from "@/lib/time/date-format-context";
import type { AccessPayload } from "../../_lib/cards-api";

type Draft = Record<string, TimeWindow>;

/**
 * What a card opens: a tick for each door, and for any door the days and hours it opens it, which
 * are all of them until limited. The list is written out in full, so a door left unticked is taken
 * away. A withdrawn card has no such dialog: nothing can be given to it.
 */
export function AccessDialog({
  open,
  busy,
  card,
  zones,
  error,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  card: CredentialDto;
  zones: readonly ZoneDto[];
  error: string | null;
  onSubmit: (zones: AccessPayload[]) => void;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const [draft, setDraft] = useState<Draft>({});
  const [editing, setEditing] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setDraft(Object.fromEntries(card.access.map((one) => [one.zoneId, { ...one }])));
    setEditing(null);
  }, [open, card]);

  const held = card.access.filter((one) => !zones.some((zone) => zone.id === one.zoneId));
  const doors = [
    ...zones.map((zone) => ({ id: zone.id, name: zone.name, open: zone.open })),
    ...held.map((one) => ({
      id: one.zoneId,
      name: `${one.zoneName} (no longer used)`,
      open: true,
    })),
  ];

  function toggle(zoneId: string, on: boolean) {
    setDraft((now) => {
      const { [zoneId]: _gone, ...rest } = now;
      return on ? { ...rest, [zoneId]: NO_LIMITS } : rest;
    });
    if (!on && editing === zoneId) setEditing(null);
  }

  function submit() {
    onSubmit(
      Object.entries(draft).map(([zoneId, window]) => ({
        zoneId,
        validFrom: window.validFrom ?? undefined,
        validUntil: window.validUntil ?? undefined,
        weekdays: window.weekdays ?? undefined,
        fromTime: window.fromTime ?? undefined,
        untilTime: window.untilTime ?? undefined,
      })),
    );
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>What this card opens</Dialog.Title>
          <Dialog.Description>{`${card.label}, held by ${card.holderName}.`}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            {doors.length === 0 ? (
              <Text color="tertiary">
                There are no doors yet. Add some under Doors &amp; templates.
              </Text>
            ) : null}
            {doors.map((door) => {
              const window = draft[door.id];
              const limits = window ? describeWindow(window, formatDate) : "";
              return (
                <div
                  key={door.id}
                  className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                >
                  <div
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                    }
                  >
                    <Checkbox
                      size="md"
                      variant="soft"
                      checked={window !== undefined}
                      onCheckedChange={(on) => toggle(door.id, on)}
                    >
                      {door.open ? door.name : `${door.name} (closed to cards)`}
                    </Checkbox>
                    {window ? (
                      <Button
                        size="sm"
                        onClick={() => setEditing(editing === door.id ? null : door.id)}
                      >
                        {editing === door.id
                          ? "Done"
                          : limits === ""
                            ? "Limit days and hours"
                            : "Change"}
                      </Button>
                    ) : null}
                  </div>
                  {window && limits !== "" && editing !== door.id ? (
                    <Text color="tertiary">{limits}</Text>
                  ) : null}
                  {window && editing === door.id ? (
                    <WindowEditor
                      value={window}
                      emptyMeans="the card then opens this door at all times"
                      onChange={(next) => setDraft((now) => ({ ...now, [door.id]: next }))}
                    />
                  ) : null}
                </div>
              );
            })}
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button variant="solid" color="accent" loading={busy} onClick={submit}>
            Save
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
