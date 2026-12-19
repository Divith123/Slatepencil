import { Button, IconButton, IconPlus, IconTrash, Input, Text } from "@repo/ui";

import type { Stop } from "../../_lib/types";

const EMPTY_STOP: Stop = { id: "", name: "", position: 0, pickupTime: null, dropTime: null };

/** An empty first stop, for a road that has none yet. */
export const firstStop = (): Stop[] => [{ ...EMPTY_STOP }];

/**
 * The stops of a road, in order, each with the times the bus is expected there. Used when a route
 * is added and when its stops are changed.
 */
export function StopsEditor({
  stops,
  editable,
  onChange,
}: {
  stops: Stop[];
  editable: boolean;
  onChange: (next: Stop[]) => void;
}) {
  const update = (index: number, changes: Partial<Stop>) =>
    onChange(stops.map((one, at) => (at === index ? { ...one, ...changes } : one)));

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
      <Text color="tertiary">
        Where the bus picks up, in order, with the times it is expected there.
      </Text>
      {stops.map((stop, index) => (
        <div
          key={stop.id || `new-${index}`}
          className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
        >
          <Input
            aria-label={`Stop ${index + 1}`}
            value={stop.name}
            disabled={!editable}
            onValueChange={(name) => update(index, { name })}
            placeholder={`Stop ${index + 1}`}
            maxLength={80}
          />
          <Input
            aria-label={`Pickup time for stop ${index + 1}`}
            value={stop.pickupTime ?? ""}
            disabled={!editable}
            onValueChange={(value) => update(index, { pickupTime: value || null })}
            placeholder="07:30"
            maxLength={5}
            className={"slatepencil-w_80px slatepencil-flex-sh_0"}
          />
          <Input
            aria-label={`Drop time for stop ${index + 1}`}
            value={stop.dropTime ?? ""}
            disabled={!editable}
            onValueChange={(value) => update(index, { dropTime: value || null })}
            placeholder="16:30"
            maxLength={5}
            className={"slatepencil-w_80px slatepencil-flex-sh_0"}
          />
          {editable ? (
            <IconButton
              size="sm"
              aria-label={`Remove stop ${index + 1}`}
              onClick={() => onChange(stops.filter((_, at) => at !== index))}
            >
              <IconTrash />
            </IconButton>
          ) : null}
        </div>
      ))}
      {editable ? (
        <div>
          <Button
            size="sm"
            variant="outline"
            startIcon={<IconPlus size="var(--t-icon-size-sm)" />}
            onClick={() => onChange([...stops, { ...EMPTY_STOP, position: stops.length }])}
          >
            Add a stop
          </Button>
        </div>
      ) : null}
      {stops.length === 0 ? <Text color="tertiary">No stops yet.</Text> : null}
    </div>
  );
}

/** The stops as the server takes them: named ones only, in order. */
export const stopsPayload = (stops: Stop[]) =>
  stops
    .filter((stop) => stop.name.trim() !== "")
    .map((stop) => ({
      id: stop.id || undefined,
      name: stop.name.trim(),
      pickupTime: stop.pickupTime,
      dropTime: stop.dropTime,
    }));
