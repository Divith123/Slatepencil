import { Card, Heading, IconPin, Tag, Text } from "@repo/ui";

import { formatDay } from "@/lib/time/dates";
import type { PortalNotice } from "../../_lib/types";
import { NoticeConfirm } from "./notice-confirm";

/** One notice from the school. `preview` shows the first lines only, for lists that link to the rest. */
export function NoticeCard({
  notice,
  preview = false,
}: {
  notice: PortalNotice;
  preview?: boolean;
}) {
  return (
    <Card.Root width="full">
      <Card.Content>
        <article
          aria-label={notice.title}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2"
            }
          >
            <Heading level={3} size="md">
              {notice.title}
            </Heading>
            {notice.pinned ? (
              <Tag color="pink" weight="medium" overflow="keep" startIcon={<IconPin />}>
                Pinned
              </Tag>
            ) : null}
          </div>
          <Text color="tertiary">{`${notice.postedBy} · ${formatDay(notice.publishedOn)}`}</Text>
          <Text
            color="secondary"
            lineClamp={preview ? 3 : undefined}
            render={
              <p
                className={
                  "slatepencil-m_0 slatepencil-ov-wrap_break-word slatepencil-white-space_pre-wrap"
                }
              />
            }
          >
            {notice.body}
          </Text>
          {preview ? null : <NoticeConfirm notice={notice} />}
          {preview && notice.requireAcknowledgement && !notice.acknowledged ? (
            <Tag color="amber" weight="medium">
              Needs your confirmation
            </Tag>
          ) : null}
        </article>
      </Card.Content>
    </Card.Root>
  );
}
