import { useRouter } from "@/lib/nav";
import { useEffect, useState, useSyncExternalStore } from "react";

import { useCan } from "@/lib/auth/access";
import { readStored, subscribeToStore, writeStored } from "@/lib/browser/local-store";
import { AppRailItem, Dropdown, IconAnnouncement, IconNotificationBadge } from "@repo/ui";

import { fetchNotices } from "../../notices/_lib/notices-api";
import type { Notice } from "../../notices/_lib/types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";

const SEEN_KEY = "slatepencil.notifications.seen";
const LATEST = 5;
const NOTICES = { q: "", status: "published", audience: "", sort: "newest" } as const;

const readSeen = () => readStored(SEEN_KEY);
const readNothing = () => null;

const SHORT_DATE = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });

/** "12 Oct", from the notice's own date. */
function publishedLabel(notice: Notice): string {
  return notice.publishedAt ? SHORT_DATE.format(new Date(notice.publishedAt)) : "";
}

/**
 * The bell on the rail. Its notifications are the notices the institution has published: the latest
 * few, with a dot while there are ones this browser has not opened the bell for. What counts as
 * seen is kept in this browser, so a notice that is new on another device shows its dot there too.
 */
export function NotificationsMenu() {
  const terms = useTerms();
  const router = useRouter();
  const canRead = useCan("communication.view");
  const seen = useSyncExternalStore(subscribeToStore, readSeen, readNothing);
  const [notices, setNotices] = useState<Notice[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!canRead) return;
    const controller = new AbortController();
    fetchNotices(NOTICES, 0, controller.signal, LATEST)
      .then((page) => {
        setNotices(page.items);
        setFailed(false);
        // The first visit starts the count from now, so an old backlog is not announced as new.
        if (readStored(SEEN_KEY) === null) writeStored(SEEN_KEY, new Date().toISOString());
      })
      .catch(() => {
        if (!controller.signal.aborted) setFailed(true);
      });
    return () => controller.abort();
  }, [canRead]);

  const unread =
    notices?.filter(
      (notice) => notice.publishedAt !== null && seen !== null && notice.publishedAt > seen,
    ).length ?? 0;

  return (
    <Dropdown.Root
      type="menu"
      onOpenChange={(open) => {
        if (open) writeStored(SEEN_KEY, new Date().toISOString());
      }}
    >
      <Dropdown.Trigger
        render={
          <AppRailItem
            label="Alerts"
            icon={IconNotificationBadge}
            badge={unread > 0 ? `${unread} unread` : undefined}
          />
        }
      />
      <Dropdown.Content side="right" align="end" sideOffset={8} width={320}>
        <Dropdown.Header>
          <Dropdown.Title>Notifications</Dropdown.Title>
        </Dropdown.Header>
        <Dropdown.Section>
          {!canRead ? (
            <Dropdown.Empty>{`${terms.notice.many} from your institution show up here.`}</Dropdown.Empty>
          ) : failed ? (
            <Dropdown.Empty>We couldn&apos;t load notifications. Try again later.</Dropdown.Empty>
          ) : notices === null ? (
            <Dropdown.Loading />
          ) : notices.length === 0 ? (
            <Dropdown.Empty>You&apos;re all caught up.</Dropdown.Empty>
          ) : (
            notices.map((notice) => (
              <Dropdown.ActionItem
                key={notice.id}
                startIcon={<IconAnnouncement size={16} />}
                description={publishedLabel(notice)}
                onClick={() => router.push("/notices")}
              >
                {notice.title}
              </Dropdown.ActionItem>
            ))
          )}
        </Dropdown.Section>
        {canRead ? (
          <>
            <Dropdown.Separator />
            <Dropdown.Section>
              <Dropdown.ActionItem onClick={() => router.push("/notices")}>
                {`View all ${lower(terms.notice.many)}`}
              </Dropdown.ActionItem>
            </Dropdown.Section>
          </>
        ) : null}
      </Dropdown.Content>
    </Dropdown.Root>
  );
}
