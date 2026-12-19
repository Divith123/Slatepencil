import { useMemo, useState } from "react";

import { IconLock, IconUserPlus, SearchInput, Section, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { usePageTitle } from "@/lib/shell/page-title";
import { useFormatDate } from "@/lib/time/date-format-context";
import { MEMBER_SORT, memberColumns } from "../../members/_components/member-columns";
import { RolePermissions } from "../../_components/role-permissions";
import { TabbedPage } from "../../_components/tabbed-page";
import type { Member, Role } from "@/lib/directory/members";

const TABS = [
  { id: "permissions", label: "Permissions", icon: IconLock },
  { id: "assignment", label: "Assignment", icon: IconUserPlus },
];

function Assignment({ members }: { members: Member[] }) {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const found = useMemo(
    () =>
      members.filter((member) => `${member.name} ${member.email}`.toLowerCase().includes(needle)),
    [members, needle],
  );
  const { rows, sorting } = useLocalSort(found, MEMBER_SORT, "");
  const formatDate = useFormatDate();
  const columns = useMemo(() => memberColumns(false, formatDate), [formatDate]);

  return (
    <Section.Root>
      <Section.Header title="Members" description="People who hold this role" />
      <div className={"slatepencil-pb_2"}>
        <SearchInput
          aria-label="Search members"
          placeholder="Search members..."
          value={query}
          onValueChange={setQuery}
        />
      </div>
      <DataGrid
        label="Members with this role"
        storageKey="settings-role-members"
        columns={columns}
        rows={rows}
        rowName={(member) => member.name}
        total={rows.length}
        noun={rows.length === 1 ? "member" : "members"}
        {...sorting}
      />
      {rows.length === 0 ? (
        <Text color="tertiary" render={<div className={"slatepencil-px_2 slatepencil-py_3"} />}>
          {members.length === 0 ? "No members assigned" : "No members match your search"}
        </Text>
      ) : null}
    </Section.Root>
  );
}

export function RoleView({
  role,
  members,
  initialTab,
}: {
  role: Role;
  members: Member[];
  initialTab?: string;
}) {
  usePageTitle(role.label);

  return (
    <TabbedPage label="Role details" tabs={TABS} initialTab={initialTab}>
      {(tab) =>
        tab === "assignment" ? <Assignment members={members} /> : <RolePermissions role={role} />
      }
    </TabbedPage>
  );
}
