import {
  IconDownload,
  IconFileUpload,
  IconSettings,
  ViewBarMenu,
  type ViewBarMenuItem,
} from "@repo/ui";

interface ImportMenu {
  /** What the rows are, in lower case. */
  many: string;
  onImport?: () => void;
  onTemplate: (format: "xlsx" | "csv") => void;
  /** Other things this list can be given from a spreadsheet, such as more guardians. */
  more?: readonly { id: string; label: string; onSelect: () => void }[];
}

/**
 * The spreadsheet entries of a list's Options menu: import, anything else that can be imported,
 * and the template to fill in, as an Excel workbook or a CSV. Without `onImport`, a person who may
 * not add anyone still gets the template.
 */
export function importMenuItems({
  many,
  onImport,
  onTemplate,
  more,
}: ImportMenu): ViewBarMenuItem[] {
  return [
    ...(onImport
      ? [
          {
            id: "import",
            label: `Import ${many}…`,
            icon: <IconFileUpload size="var(--t-icon-size-md)" />,
            onSelect: onImport,
          },
        ]
      : []),
    ...(more ?? []).map((item) => ({
      id: item.id,
      label: item.label,
      onSelect: item.onSelect,
      icon: <IconFileUpload size="var(--t-icon-size-md)" />,
    })),
    {
      id: "template",
      label: "Download template (.xlsx)",
      icon: <IconDownload size="var(--t-icon-size-md)" />,
      onSelect: () => onTemplate("xlsx"),
    },
    {
      id: "template-csv",
      label: "Download template (CSV)",
      icon: <IconDownload size="var(--t-icon-size-md)" />,
      onSelect: () => onTemplate("csv"),
    },
  ];
}

/** The Options menu of a list that people can be brought into from a spreadsheet. */
export function ImportOptionsButton(menu: ImportMenu) {
  return (
    <ViewBarMenu
      label="Options"
      icon={<IconSettings size="var(--t-icon-size-md)" />}
      items={importMenuItems(menu)}
    />
  );
}
