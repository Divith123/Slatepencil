import { useCallback, useMemo, useState } from "react";

import { IconKey, IconTag, IconTicket, SegmentedControl, Switch, Tag, Text } from "@repo/ui";

import { zoneDefaultLabel, type TemplateDto, type ZoneDto } from "@/lib/domain/cards";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchTemplates, fetchZones } from "../../_lib/cards-api";
import { TemplatePanel } from "./template-panel";
import { ZonePanel } from "./zone-panel";

type Part = "doors" | "templates";
type Panel = { kind: Part; id: string | null } | null;

/**
 * The doors cards can open and the templates they are made from. Both are short lists, so each is
 * read whole. Nothing here is deleted: a door or a template is stopped, because cards and scans
 * name it.
 */
export function SetupView({
  initialZones,
  initialTemplates,
  canEdit,
}: {
  initialZones: ZoneDto[];
  initialTemplates: TemplateDto[];
  canEdit: boolean;
}) {
  const terms = useTerms();
  const [part, setPart] = useState<Part>("doors");
  const [zones, setZones] = useState(initialZones);
  const [templates, setTemplates] = useState(initialTemplates);
  const [withRetired, setWithRetired] = useState(false);
  const [panel, setPanel] = useState<Panel>(null);

  const reload = useCallback(async (retired: boolean) => {
    const [nextZones, nextTemplates] = await Promise.all([
      fetchZones(retired),
      fetchTemplates(retired),
    ]);
    setZones(nextZones);
    setTemplates(nextTemplates);
  }, []);

  const doors = part === "doors";
  const count = doors ? zones.length : templates.length;
  const openZone = panel?.kind === "doors" ? zones.find((one) => one.id === panel.id) : undefined;
  const openTemplate =
    panel?.kind === "templates" ? templates.find((one) => one.id === panel.id) : undefined;

  const zoneColumns = useMemo<GridColumn<ZoneDto>[]>(
    () => [
      {
        id: "name",
        label: "Door",
        icon: <IconKey />,
        width: 240,
        primary: true,
        render: (zone) => (
          <Text weight="medium" color={zone.retired ? "tertiary" : "primary"}>
            {zone.name}
          </Text>
        ),
      },
      {
        id: "given",
        label: "Given to",
        icon: <IconTag />,
        width: 240,
        tone: "secondary",
        render: (zone) => (
          <Text color="secondary">
            {zoneDefaultLabel(zone.defaultFor, lower(terms.person.one))}
          </Text>
        ),
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 160,
        render: (zone) =>
          zone.retired ? (
            <Tag color="gray">Not used</Tag>
          ) : zone.open ? (
            <Tag color="green" weight="medium">
              Open to cards
            </Tag>
          ) : (
            <Tag color="red" weight="medium">
              Closed to cards
            </Tag>
          ),
      },
    ],
    [terms],
  );

  const templateColumns = useMemo<GridColumn<TemplateDto>[]>(
    () => [
      {
        id: "name",
        label: "Template",
        icon: <IconTicket />,
        width: 240,
        primary: true,
        render: (template) => (
          <Text weight="medium" color={template.retired ? "tertiary" : "primary"}>
            {template.name}
          </Text>
        ),
      },
      {
        id: "holder",
        label: "For",
        icon: <IconTag />,
        width: 130,
        render: (template) => (
          <Text>{template.holder === "student" ? terms.person.many : "Staff"}</Text>
        ),
      },
      {
        id: "months",
        label: "Good for",
        icon: <IconTag />,
        width: 130,
        render: (template) => (
          <Text>{`${template.validMonths} ${template.validMonths === 1 ? "month" : "months"}`}</Text>
        ),
      },
      {
        id: "accent",
        label: "Colour",
        icon: <IconTag />,
        width: 120,
        render: (template) => <Tag color={template.accent}>{template.accent}</Tag>,
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 120,
        render: (template) =>
          template.retired ? <Tag color="gray">Not used</Tag> : <Tag color="green">In use</Tag>,
      },
    ],
    [terms],
  );

  function done() {
    setPanel(null);
    void reload(withRetired);
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton
            label={doors ? "Add a door" : "Add a template"}
            onClick={() => setPanel({ kind: part, id: null })}
          />
        ) : undefined
      }
      empty={
        count === 0 && !withRetired ? (
          <EmptyList
            title={doors ? "No doors yet" : "No templates yet"}
            description={
              doors
                ? "A door is anywhere a card can open: a gate, the library, a lab. Add the ones you want cards to open, then say whose cards are given each."
                : "A template says whose card it is, how many months it is good for and how it looks. Add one for each kind of card you issue."
            }
            actions={[
              canEdit && {
                label: doors ? "Add a door" : "Add a template",
                onClick: () => setPanel({ kind: part, id: null }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Doors and templates view",
        start: <ViewName name={doors ? "Doors" : "Templates"} count={count} />,
        details: (
          <SegmentedControl
            aria-label="Doors or templates"
            value={part}
            onValueChange={(next) => {
              setPart(next === "templates" ? "templates" : "doors");
              setPanel(null);
            }}
            options={[
              { value: "doors", label: "Doors" },
              { value: "templates", label: "Templates" },
            ]}
          />
        ),
        end: (
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
            <Text color="secondary">Show those not used</Text>
            <Switch
              aria-label="Show those not used"
              checked={withRetired}
              onCheckedChange={(next) => {
                setWithRetired(next);
                void reload(next);
              }}
            />
          </div>
        ),
      }}
      panel={{
        open: panel !== null,
        label: doors ? "Door" : "Template",
        content:
          panel?.kind === "doors" && (panel.id === null || openZone) ? (
            <ZonePanel
              key={panel.id ?? "new"}
              zone={openZone ?? null}
              onDone={done}
              onClose={() => setPanel(null)}
            />
          ) : panel?.kind === "templates" && (panel.id === null || openTemplate) ? (
            <TemplatePanel
              key={panel.id ?? "new"}
              template={openTemplate ?? null}
              onDone={done}
              onClose={() => setPanel(null)}
            />
          ) : null,
      }}
    >
      {doors ? (
        <DataGrid
          label="Doors"
          storageKey="cards-doors"
          columns={zoneColumns}
          rows={zones}
          rowName={(zone) => zone.name}
          openId={panel?.kind === "doors" ? panel.id : null}
          onOpen={canEdit ? (id) => setPanel({ kind: "doors", id }) : undefined}
          pending={false}
          total={zones.length}
          noun={zones.length === 1 ? "door" : "doors"}
        />
      ) : (
        <DataGrid
          label="Templates"
          storageKey="cards-templates"
          columns={templateColumns}
          rows={templates}
          rowName={(template) => template.name}
          openId={panel?.kind === "templates" ? panel.id : null}
          onOpen={canEdit ? (id) => setPanel({ kind: "templates", id }) : undefined}
          pending={false}
          total={templates.length}
          noun={templates.length === 1 ? "template" : "templates"}
        />
      )}
    </RecordListLayout>
  );
}
