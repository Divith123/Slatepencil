import { Link } from "@/lib/nav";
import { usePathname, useRouter } from "@/lib/nav";
import { useShownPath } from "@/lib/navigation/pending";
import { useEffect, useRef, useState } from "react";

import {
  Dropdown,
  IconComment,
  IconDotsVertical,
  IconEdit,
  IconPlus,
  IconTrash,
  Input,
  LightIconButton,
  NavigationDrawerItem,
  NavigationDrawerSection,
  useNavigationDrawer,
} from "@repo/ui";

import { ConfirmDialog } from "../../../_components/dialogs/confirm-dialog";
import type { AiThread } from "../../ai/_lib/ai-api";
import {
  deleteThread,
  refreshThreads,
  renameThread,
  useAiThreads,
} from "../../ai/_lib/threads-store";
import { useBusy } from "@/lib/ui/busy";

const NEW_CHAT_LABEL = "New chat";

function RenameField({
  thread,
  onDone,
}: {
  thread: AiThread;
  onDone: (title: string | null) => void;
}) {
  const [value, setValue] = useState(thread.title);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  return (
    <Input
      ref={inputRef}
      size="sm"
      aria-label="Chat name"
      placeholder="Chat name"
      value={value}
      onValueChange={setValue}
      onFocus={(event) => event.currentTarget.select()}
      onBlur={() => onDone(value)}
      onKeyDown={(event) => {
        if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
        if (event.key === "Enter") {
          event.preventDefault();
          onDone(value);
        }
        if (event.key === "Escape") onDone(null);
      }}
    />
  );
}

function ThreadActions({ onRename, onDelete }: { onRename: () => void; onDelete: () => void }) {
  return (
    <Dropdown.Root type="menu">
      <Dropdown.Trigger
        render={
          <LightIconButton size="sm" emphasis="subtle" aria-label="Chat actions">
            <IconDotsVertical />
          </LightIconButton>
        }
      />
      <Dropdown.Content align="end">
        <Dropdown.Section>
          <Dropdown.ActionItem startIcon={<IconEdit size={16} />} onClick={onRename}>
            Rename
          </Dropdown.ActionItem>
          <Dropdown.ActionItem
            color="danger"
            startIcon={<IconTrash size={16} />}
            onClick={onDelete}
          >
            Delete
          </Dropdown.ActionItem>
        </Dropdown.Section>
      </Dropdown.Content>
    </Dropdown.Root>
  );
}

/** The drawer's content in the AI mode: a new chat, then the recent conversations. */
export function AiNav() {
  const pathname = usePathname();
  const shownPath = useShownPath();
  const router = useRouter();
  const { expanded } = useNavigationDrawer();
  const { threads, loaded } = useAiThreads();
  const [recentOpen, setRecentOpen] = useState(true);
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<AiThread | null>(null);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    void refreshThreads();
  }, []);

  const confirmDelete = async () => {
    if (deleting === null) return;
    await runBusy(async () => {
      const removed = await deleteThread(deleting.id);
      if (removed) {
        if (pathname === `/ai/${deleting.id}`) router.push("/ai");
        setDeleting(null);
      }
    });
  };

  return (
    <nav
      aria-label="Chats"
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
    >
      <NavigationDrawerSection>
        <NavigationDrawerItem
          render={<Link href="/ai" />}
          icon={IconPlus}
          label={NEW_CHAT_LABEL}
          active={shownPath === "/ai"}
        />
      </NavigationDrawerSection>

      {loaded && threads.length > 0 ? (
        <NavigationDrawerSection title="Recent" open={recentOpen} onOpenChange={setRecentOpen}>
          {threads.map((thread) => {
            if (renamingId === thread.id && expanded) {
              return (
                <RenameField
                  key={thread.id}
                  thread={thread}
                  onDone={(title) => {
                    setRenamingId(null);
                    if (title !== null && title.trim() !== thread.title) {
                      void renameThread(thread.id, title);
                    }
                  }}
                />
              );
            }
            return (
              <NavigationDrawerItem
                key={thread.id}
                render={<Link href={`/ai/${thread.id}`} />}
                icon={expanded ? undefined : IconComment}
                label={thread.title || NEW_CHAT_LABEL}
                active={shownPath === `/ai/${thread.id}`}
                rightOptions={
                  <ThreadActions
                    onRename={() => setRenamingId(thread.id)}
                    onDelete={() => setDeleting(thread)}
                  />
                }
              />
            );
          })}
        </NavigationDrawerSection>
      ) : null}

      <ConfirmDialog
        open={deleting !== null}
        title="Delete this chat?"
        body="The conversation and its messages are removed for good."
        confirmLabel="Delete"
        tone="danger"
        busy={busy}
        onConfirm={() => void confirmDelete()}
        onCancel={() => setDeleting(null)}
      />
    </nav>
  );
}
