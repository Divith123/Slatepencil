import { useEffect, useRef, useState } from "react";

import { Button, PageContent, Section } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchNotices, markNoticesRead } from "../../_lib/notices-api";
import type { PortalNotice } from "../../_lib/types";
import { NoticeCard } from "./notice-card";
import { PortalEmpty } from "../shell/portal-empty";
import { lower, counted } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";

/** Everything the school has said to guardians that is still on show, with the pinned ones first. */
export function NoticesView({
  initial,
  pageSize,
}: {
  initial: { notices: PortalNotice[]; total: number };
  pageSize: number;
}) {
  const terms = useTerms();
  const [notices, setNotices] = useState(initial.notices);
  const [total, setTotal] = useState(initial.total);
  const [busy, runBusy] = useBusy();
  const fail = useFailureToast();

  // What is on the page counts as read, once each, a batch at a time.
  const noted = useRef(new Set<string>());
  const shown = notices.map((item) => item.id).join(",");
  useEffect(() => {
    const fresh = shown.split(",").filter((id) => id !== "" && !noted.current.has(id));
    for (let at = 0; at < fresh.length; at += 50) {
      const batch = fresh.slice(at, at + 50);
      markNoticesRead(batch)
        .then(() => batch.forEach((id) => noted.current.add(id)))
        .catch(() => undefined);
    }
  }, [shown]);

  async function showMore() {
    await runBusy(async () => {
      try {
        const page = await fetchNotices(pageSize, notices.length);
        setNotices((current) => [
          ...current,
          ...page.notices.filter((item) => !current.some((kept) => kept.id === item.id)),
        ]);
        setTotal(page.total);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <PageContent>
      <Section.Root>
        <Section.Header
          title={terms.notice.many}
          description={
            total === 0
              ? undefined
              : `${counted(total, terms.notice)} from the ${lower(terms.institution.one)}.`
          }
        />
        {notices.length === 0 ? (
          <PortalEmpty
            mascot="radio"
            title={`Nothing from the ${lower(terms.institution.one)} right now`}
            description={`${terms.notice.many} for you appear here when the ${lower(terms.institution.one)} posts them.`}
          />
        ) : (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            {notices.map((notice) => (
              <NoticeCard key={notice.id} notice={notice} />
            ))}
            {notices.length < total ? (
              <div className={"slatepencil-d_flex slatepencil-jc_center"}>
                <Button loading={busy} onClick={() => void showMore()}>
                  {`Show earlier ${lower(terms.notice.many)}`}
                </Button>
              </div>
            ) : null}
          </div>
        )}
      </Section.Root>
    </PageContent>
  );
}
