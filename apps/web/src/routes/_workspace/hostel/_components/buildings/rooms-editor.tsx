import { useState } from "react";

import { Text } from "@repo/ui";

import type { BedDto, BuildingDto, RoomDto } from "@/lib/domain/hostel";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  createBed,
  createRoom,
  deleteBed,
  deleteRoom,
  updateBed,
  updateRoom,
} from "../../_lib/hostel-api";
import { AddBedForm, AddRoomForm } from "./add-forms";
import { RoomBlock } from "./room-block";

type Asked = { kind: "room"; room: RoomDto } | { kind: "bed"; room: RoomDto; bed: BedDto } | null;

/**
 * The rooms of one building and the beds in them. Every change goes to the server, which answers
 * with the building as it now is; a bed with someone in it can be neither switched off nor removed
 * here, and the server refuses it too.
 */
export function RoomsEditor({
  building,
  canEdit,
  canDelete,
  onChanged,
}: {
  building: BuildingDto;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: () => void;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [asked, setAsked] = useState<Asked>(null);

  /** Runs a change, tells the person if it was refused, and says whether it went through. */
  async function act(work: () => Promise<unknown>): Promise<boolean> {
    let done = false;
    await runBusy(async () => {
      try {
        await work();
        onChanged();
        done = true;
      } catch (failure) {
        fail(failure);
      }
    });
    return done;
  }

  const question = asked
    ? asked.kind === "room"
      ? {
          title: "Remove this room?",
          body: `Room ${asked.room.label} and its ${asked.room.beds.length === 1 ? "bed" : "beds"} will be removed for good. A room that has housed anyone cannot be removed, only switched off.`,
          confirmLabel: "Remove room",
        }
      : {
          title: "Remove this bed?",
          body: `Bed ${asked.bed.label} in room ${asked.room.label} will be removed for good. A bed that has housed anyone cannot be removed, only switched off.`,
          confirmLabel: "Remove bed",
        }
    : null;

  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-px_3"}
    >
      {building.rooms.length === 0 ? (
        <Text color="tertiary">
          {canEdit
            ? "No rooms yet. Add the first one below."
            : "No rooms have been added to this building yet."}
        </Text>
      ) : null}
      {building.rooms.map((room) => (
        <RoomBlock
          key={room.id}
          room={room}
          disabled={busy}
          canEdit={canEdit}
          canDelete={canDelete}
          onSwitchRoom={(one) => void act(() => updateRoom(one.id, { active: !one.active }))}
          onRemoveRoom={(one) => setAsked({ kind: "room", room: one })}
          onSwitchBed={(bed) => void act(() => updateBed(bed.id, { active: !bed.active }))}
          onRemoveBed={(bed) => setAsked({ kind: "bed", room, bed })}
          addBed={
            <AddBedForm
              roomLabel={room.label}
              disabled={busy}
              onAdd={(label) => act(() => createBed({ roomId: room.id, label }))}
            />
          }
        />
      ))}
      {canEdit ? (
        <AddRoomForm
          disabled={busy}
          onAdd={(room) => act(() => createRoom({ buildingId: building.id, ...room }))}
        />
      ) : null}
      <ConfirmDialog
        open={asked !== null}
        title={question?.title ?? ""}
        body={question?.body ?? ""}
        confirmLabel={question?.confirmLabel ?? "Remove"}
        tone="danger"
        busy={busy}
        onCancel={() => setAsked(null)}
        onConfirm={() => {
          if (!asked) return;
          const target = asked;
          void act(() =>
            target.kind === "room" ? deleteRoom(target.room.id) : deleteBed(target.bed.id),
          ).then((done) => {
            if (done) setAsked(null);
          });
        }}
      />
    </div>
  );
}
