import { useMemo, useState, type ReactNode } from "react";

import { IconFilter, ViewBar, ViewBarPicker } from "@repo/ui";

import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { SheetStudent } from "../../_lib/types";

const NO_SECTION = "none";

type Person = Pick<SheetStudent, "name" | "admissionNumber" | "sectionName">;

/** What a sheet shows until it has arrived: grey bars, or why it could not. */
export function SheetPending({ error }: { error: string | null }) {
  return error ? (
    <ListMessage tone="danger">{error}</ListMessage>
  ) : (
    <PanelPlaceholder error={null} />
  );
}

/**
 * A sheet of students under a bar that says how many are shown, searches them by name or number
 * and, where the group has sections, narrows to one so a teacher can mark just theirs. The
 * sheet itself is `children`, given the students that are left.
 */
export function FilteredSheet<Row extends Person>({
  rows,
  children,
}: {
  rows: readonly Row[];
  children: (shown: Row[]) => ReactNode;
}) {
  const terms = useTerms();
  const [text, setText] = useState("");
  const [section, setSection] = useState("");

  const shown = useMemo(() => {
    const query = text.trim().toLowerCase();
    return rows.filter(
      (row) =>
        (section === "" ||
          (section === NO_SECTION ? row.sectionName === null : row.sectionName === section)) &&
        (query === "" ||
          row.name.toLowerCase().includes(query) ||
          (row.admissionNumber ?? "").toLowerCase().includes(query)),
    );
  }, [rows, text, section]);
  const sections = useMemo(
    () => [...new Set(rows.flatMap((row) => (row.sectionName ? [row.sectionName] : [])))],
    [rows],
  );

  return (
    <>
      <ViewBar
        aria-label={`${terms.person.many} on this sheet`}
        start={<ViewName name={terms.person.many} count={shown.length.toLocaleString("en-US")} />}
        end={
          <>
            <RecordSearch
              label={`Search ${lower(terms.person.many)}`}
              value={text}
              onChange={setText}
            />
            {sections.length > 0 ? (
              <ViewBarPicker
                label={terms.section.one}
                title={terms.section.one}
                icon={<IconFilter size="var(--t-icon-size-md)" />}
                options={[
                  { id: "", label: `All ${lower(terms.section.many)}` },
                  ...sections.map((name) => ({ id: name, label: name })),
                  ...(rows.some((row) => row.sectionName === null)
                    ? [{ id: NO_SECTION, label: `No ${lower(terms.section.one)}` }]
                    : []),
                ]}
                value={section}
                active={section !== ""}
                onValueChange={setSection}
              />
            ) : null}
          </>
        }
      />
      {shown.length === 0 ? (
        <ListMessage>No {lower(terms.person.many)} match this search.</ListMessage>
      ) : (
        children(shown)
      )}
    </>
  );
}
