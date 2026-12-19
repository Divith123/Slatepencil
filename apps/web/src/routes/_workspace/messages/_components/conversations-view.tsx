import { useRouter } from "@/lib/nav";

import type { ConversationListDto } from "@/lib/domain/messages";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useConversationList } from "../_lib/use-conversation-list";
import { useConversationColumns } from "./conversation-columns";
import { ConversationFilterChips, ConversationFilters } from "./conversation-filters";
import { NewConversationPanel } from "./new-conversation-panel";

/** The inbox: what is new, what nobody has picked up yet, and everything under way with families. */
export function ConversationsView({
  initial,
  canEdit,
}: {
  initial: ConversationListDto;
  canEdit: boolean;
}) {
  const router = useRouter();
  const say = usePhrase();
  const list = useConversationList(initial);
  const columns = useConversationColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { conversations, total, counts, query } = list;
  const narrowed = Object.values(list.filters).some((value) => value !== "") || query.q !== "";
  const empty = total === 0 && !narrowed && !list.loading && !list.error;

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New message" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="otter"
            title="No conversations yet"
            description={say(
              "Write to the {guardian.many} of a {person}, or wait for them to write to you from the portal. Every message is kept, with how far it got.",
            )}
            actions={[canEdit && { label: "New message", onClick: () => setPanel("new") }]}
          />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Unread", value: counts.unread.toLocaleString("en-US") },
            {
              label: "Waiting for someone",
              value: counts.unassigned.toLocaleString("en-US"),
              hint: "Nobody holds them yet",
            },
            { label: "Held by me", value: counts.mine.toLocaleString("en-US") },
            { label: "Open", value: counts.open.toLocaleString("en-US") },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Messages view",
        start: <ViewName name="Conversations" count={total.toLocaleString("en-US")} />,
        end: <ConversationFilters list={list} />,
        details: narrowed ? <ConversationFilterChips list={list} /> : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New message",
        content:
          shown === "new" ? (
            <NewConversationPanel
              onClose={closePanel}
              onCreated={(created) => router.push(`/messages/${created.id}`)}
            />
          ) : null,
      }}
    >
      {conversations.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={
            narrowed
              ? "No conversations match these filters."
              : "There are no conversations to show."
          }
        />
      ) : (
        <DataGrid
          label="Conversations"
          storageKey="conversations"
          columns={columns}
          rows={conversations}
          rowName={(row) => row.subject}
          onOpen={(id) => router.push(`/messages/${id}`)}
          total={total}
          noun={total === 1 ? "conversation" : "conversations"}
          hasMore={conversations.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
