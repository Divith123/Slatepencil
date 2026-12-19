import { Fragment, useMemo, useState } from "react";

import type {
  CertificateTemplateDetailDto,
  CertificateTemplateDto,
} from "@/lib/domain/certificates";
import { IconAlignLeft, IconCertificate, IconTag, Section, Tag, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { RecordSidePanel } from "@/routes/_components/records/layout/record-side-panel";
import { usePanelOpening, useRecordPanel } from "@/lib/lists/record-list";
import { kindLabel } from "../../../certificates/_lib/presentation";
import { SettingsPage } from "../../_components/settings-page";
import { TemplatePanel } from "./template-panel";

type Panel = { kind: "new" } | { kind: "template"; id: string };

/** The institution's certificate templates: in use first, then those archived. */
export function TemplatesView({ templates: initial }: { templates: CertificateTemplateDto[] }) {
  const [templates, setTemplates] = useState(initial);
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(null);
  const opening = usePanelOpening(panel !== null);
  const rows = useMemo(
    () => templates.toSorted((a, b) => Number(a.archived) - Number(b.archived)),
    [templates],
  );

  const columns = useMemo<GridColumn<CertificateTemplateDto>[]>(
    () => [
      {
        id: "name",
        label: "Template",
        icon: <IconAlignLeft />,
        width: 200,
        primary: true,
        render: (row) => row.name,
      },
      {
        id: "kind",
        label: "Kind",
        icon: <IconTag />,
        width: 180,
        tone: "secondary",
        render: (row) => kindLabel(row.kind),
      },
      {
        id: "prefix",
        label: "Numbered",
        icon: <IconCertificate />,
        width: 140,
        tone: "secondary",
        render: (row) => `${row.prefix}-YYYY-0001`,
      },
      {
        id: "issued",
        label: "Issued",
        icon: <IconCertificate />,
        width: 100,
        tone: "secondary",
        render: (row) => (row.issuedCount === 0 ? "" : row.issuedCount),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 110,
        render: (row) =>
          row.archived ? (
            <Tag color="gray" weight="medium">
              Archived
            </Tag>
          ) : (
            <Tag color="green" weight="medium">
              In use
            </Tag>
          ),
      },
    ],
    [],
  );

  function saved(next: CertificateTemplateDetailDto) {
    setTemplates((list) =>
      list.some((one) => one.id === next.id)
        ? list.map((one) => (one.id === next.id ? next : one))
        : [...list, next],
    );
    setPanel({ kind: "template", id: next.id });
  }

  return (
    <SettingsPage
      title="Certificate templates"
      description="The wording, numbering and signatory of each certificate the institution issues."
    >
      <Section.Root>
        <Section.Header
          title="All templates"
          description="A change of wording is kept as a new version. A certificate already issued keeps the wording it was issued with."
          adornment={
            <NewRecordButton label="New template" onClick={() => setPanel({ kind: "new" })} />
          }
        />
        {templates.length === 0 ? (
          <EmptyList
            mascot="panda"
            title="No templates yet"
            description="Start from the wording Slatepencil suggests for an enrolment, transfer or character certificate, and change it to your own."
            actions={[{ label: "Add a template", onClick: () => setPanel({ kind: "new" }) }]}
          />
        ) : (
          <>
            <DataGrid
              label="Certificate templates"
              storageKey="certificate-templates"
              columns={columns}
              rows={rows}
              rowName={(row) => row.name}
              openId={panel?.kind === "template" ? panel.id : null}
              onOpen={(id) => setPanel({ kind: "template", id })}
              total={rows.length}
              noun={rows.length === 1 ? "template" : "templates"}
            />
            <Text color="tertiary">
              The year in a number is the year it is issued; each template counts from 1 every year.
            </Text>
          </>
        )}
      </Section.Root>

      <RecordSidePanel
        open={panel !== null}
        label={shown?.kind === "new" ? "New template" : "Certificate template"}
      >
        <Fragment key={opening}>
          {shown ? (
            <TemplatePanel
              key={shown.kind === "template" ? shown.id : "new"}
              id={shown.kind === "template" ? shown.id : null}
              onSaved={saved}
              onClose={closePanel}
            />
          ) : null}
        </Fragment>
      </RecordSidePanel>
    </SettingsPage>
  );
}
