import type { ReactNode } from "react";

import { Button, IconButton, IconTrash, Tag, Text } from "@repo/ui";

import type { BedDto, RoomDto } from "@/lib/domain/hostel";

function BedLine({
  bed,
  disabled,
  canEdit,
  canDelete,
  onSwitch,
  onRemove,
}: {
  bed: BedDto;
  disabled: boolean;
  canEdit: boolean;
  canDelete: boolean;
  onSwitch: (bed: BedDto) => void;
  onRemove: (bed: BedDto) => void;
}) {
  return (
    <li className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
      <Text weight="medium" className={"slatepencil-min-w_64px"}>{`Bed ${bed.label}`}</Text>
      <Text
        color={bed.occupant ? "primary" : "tertiary"}
        className={"slatepencil-min-w_0px slatepencil-flex_1"}
      >
        {bed.occupant ? bed.occupant.studentName : bed.active ? "Free" : "Switched off"}
      </Text>
      {!bed.active ? (
        <Tag color="gray" weight="medium">
          Off
        </Tag>
      ) : null}
      {canEdit && !bed.occupant ? (
        <Button size="sm" variant="ghost" disabled={disabled} onClick={() => onSwitch(bed)}>
          {bed.active ? "Switch off" : "Switch on"}
        </Button>
      ) : null}
      {canDelete && !bed.occupant ? (
        <IconButton
          size="sm"
          aria-label={`Remove bed ${bed.label}`}
          disabled={disabled}
          onClick={() => onRemove(bed)}
        >
          <IconTrash />
        </IconButton>
      ) : null}
    </li>
  );
}

/** One room: its beds, who is in each, and the ways to switch a bed or the room off or remove them. */
export function RoomBlock({
  room,
  disabled,
  canEdit,
  canDelete,
  onSwitchRoom,
  onRemoveRoom,
  onSwitchBed,
  onRemoveBed,
  addBed,
}: {
  room: RoomDto;
  disabled: boolean;
  canEdit: boolean;
  canDelete: boolean;
  onSwitchRoom: (room: RoomDto) => void;
  onRemoveRoom: (room: RoomDto) => void;
  onSwitchBed: (bed: BedDto) => void;
  onRemoveBed: (bed: BedDto) => void;
  /** The form that adds a bed to this room, drawn under its beds. */
  addBed: ReactNode;
}) {
  const occupied = room.beds.filter((bed) => bed.occupant).length;
  const anyone = occupied > 0;

  return (
    <section
      aria-label={`Room ${room.label}`}
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-p_3"
      }
    >
      <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
        <Text weight="medium" className={"slatepencil-min-w_0px slatepencil-flex_1"}>
          {`Room ${room.label}`}
        </Text>
        <Text color="tertiary">{`Floor ${room.floor}`}</Text>
        <Tag color={room.active ? "gray" : "orange"} weight="medium">
          {room.active ? `${occupied} of ${room.beds.length}` : "Off"}
        </Tag>
        {canEdit && !anyone ? (
          <Button size="sm" variant="ghost" disabled={disabled} onClick={() => onSwitchRoom(room)}>
            {room.active ? "Switch off" : "Switch on"}
          </Button>
        ) : null}
        {canDelete && !anyone ? (
          <IconButton
            size="sm"
            aria-label={`Remove room ${room.label}`}
            disabled={disabled}
            onClick={() => onRemoveRoom(room)}
          >
            <IconTrash />
          </IconButton>
        ) : null}
      </div>
      {room.beds.length === 0 ? (
        <Text color="tertiary">No beds in this room yet.</Text>
      ) : (
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_0"
          }
        >
          {room.beds.map((bed) => (
            <BedLine
              key={bed.id}
              bed={bed}
              disabled={disabled}
              canEdit={canEdit}
              canDelete={canDelete}
              onSwitch={onSwitchBed}
              onRemove={onRemoveBed}
            />
          ))}
        </ul>
      )}
      {canEdit ? addBed : null}
    </section>
  );
}
