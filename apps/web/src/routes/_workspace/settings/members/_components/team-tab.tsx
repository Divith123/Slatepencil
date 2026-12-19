import { useMemo, useState } from "react";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useRouter } from "@/lib/nav";

import { SearchInput, Section, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { MEMBER_SORT, memberColumns } from "./member-columns";
import type { Member } from "@/lib/directory/members";

function matches(member: Member, query: string): boolean {
  const terms = query.trim().toLowerCase().split(/\s+/);
  const haystack = `${member.name} ${member.email}`.toLowerCase();
  return terms.every((term) => haystack.includes(term));
}

/**
 * `canOpen` is whether the viewer may manage members: only then does a row lead anywhere, since
 * the member page is where roles change and people are removed. Nobody opens their own row.
 */
export function TeamTab({ members, canOpen }: { members: Member[]; canOpen: boolean }) {
  const router = useRouter();
  const [query, setQuery] = useState("");
  const found = query.trim() ? members.filter((member) => matches(member, query)) : members;
  const { rows, sorting } = useLocalSort(found, MEMBER_SORT, "");
  const formatDate = useFormatDate();
  const columns = useMemo(() => memberColumns(true, formatDate), [formatDate]);

  return (
    <Section.Root>
      <Section.Header
        title="Manage Members"
        description="Manage the members of your workspace here"
      />
      <div
        className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-pb_2"}
      >
        <SearchInput
          aria-label="Search a team member"
          placeholder="Search a team member..."
          value={query}
          onValueChange={setQuery}
        />
      </div>
      <DataGrid
        label="Team members"
        storageKey="settings-members"
        columns={columns}
        rows={rows}
        rowName={(member) => member.name}
        onOpen={canOpen ? (id) => router.push(`/settings/members/${id}`) : undefined}
        openable={(member) => !member.isCurrentUser}
        total={rows.length}
        noun={rows.length === 1 ? "member" : "members"}
        {...sorting}
      />
      {rows.length === 0 ? (
        <Text color="tertiary" render={<div className={"slatepencil-px_2 slatepencil-py_3"} />}>
          {query.trim() ? "No members match your search" : "No members"}
        </Text>
      ) : null}
    </Section.Root>
  );
}
