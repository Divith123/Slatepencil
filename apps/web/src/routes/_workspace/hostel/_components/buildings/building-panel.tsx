import {
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBuildings,
  IconPhone,
  IconSquareRoundedCheck,
  IconTag,
  IconUser,
  SidePanel,
  Text,
} from "@repo/ui";

import type { BuildingDto } from "@/lib/domain/hostel";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { updateBuilding, type BuildingPayload } from "../../_lib/hostel-api";
import { RoomsEditor } from "./rooms-editor";

const STATES = [
  { value: "on", label: "In use" },
  { value: "off", label: "Switched off" },
];

/**
 * One building beside the list: its details, each edited in place, then its rooms and beds. A new
 * building is added in `NewBuildingPanel`.
 */
export function BuildingPanel({
  building,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  building: BuildingDto;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: () => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();

  /** Sends only what changed; the server keeps every other field. */
  async function change(changes: BuildingPayload) {
    await updateBuilding(building.id, changes);
    onChanged();
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBuildings size="var(--t-icon-size-md)" />}>
            {building.name}
          </Chip>
        }
        menu={
          canDelete
            ? { optionsLabel: "Building options", deleteLabel: "Remove building", onDelete }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {building.name}
          </Heading>
          <Text color="tertiary">
            {building.capacity === 0
              ? "No beds can be given out yet."
              : `${building.occupied} of ${building.capacity} beds in use.`}
          </Text>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={building.name}
            onSave={async (name) => {
              if (name.trim() === "") throw new Error("Give the building a name.");
              await change({ name: name.trim() });
            }}
          />
          <TextProperty
            icon={<IconTag />}
            label="Code"
            value={building.code}
            onSave={async (code) => {
              if (code.trim() === "") throw new Error("Give the building a short code.");
              await change({ code: code.trim().toUpperCase() });
            }}
          />
          <TextProperty
            icon={<IconUser />}
            label="Warden"
            placeholder="No warden yet"
            value={building.wardenName}
            onSave={(wardenName) => change({ wardenName: wardenName.trim() })}
          />
          <TextProperty
            icon={<IconPhone />}
            label="Warden's phone"
            placeholder="No phone yet"
            value={building.wardenPhone}
            onSave={(wardenPhone) => change({ wardenPhone: wardenPhone.trim() })}
          />
          <SelectProperty
            icon={<IconSquareRoundedCheck />}
            label="Status"
            value={building.active ? "on" : "off"}
            options={STATES}
            onSave={(next) => change({ active: next === "on" })}
          />
        </RecordProperties>

        <DetailSection title="Rooms and beds">
          <RoomsEditor
            building={building}
            canEdit={canEdit}
            canDelete={canDelete}
            onChanged={onChanged}
          />
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
