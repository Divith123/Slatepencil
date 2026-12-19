import { Link } from "@/lib/nav";
import { requestLabel, type RequestDto } from "@/lib/domain/requests";
import { Button, Section, Tag, Text } from "@repo/ui";

import { formatDayShort } from "@/lib/time/dates";
import { TYPE_ICONS, typeLabel } from "../../requests/_lib/presentation";

/**
 * The requests waiting on this person, as a short preview over their tasks. The list is already
 * free of confidential types; the inbox is where everything else is read and decided.
 */
export function RequestRows({ requests, total }: { requests: RequestDto[]; total: number }) {
  return (
    <Section.Root>
      <Section.Header
        title="Requests waiting on you"
        adornment={<Text color="tertiary">{total}</Text>}
      />
      <ul
        className={
          "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0"
        }
      >
        {requests.map((request) => {
          const Icon = TYPE_ICONS[request.type];
          return (
            <li
              key={request.id}
              className={
                "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_1 slatepencil-py_1.5"
              }
            >
              <span aria-hidden className={"slatepencil-pt_0.5"}>
                <Icon size="var(--t-icon-size-md)" color="var(--t-font-color-tertiary)" />
              </span>
              <div
                className={
                  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_1"
                }
              >
                <Text
                  weight="medium"
                  render={<span className={"slatepencil-ov-wrap_break-word"} />}
                >
                  {request.subject}
                </Text>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                  }
                >
                  <Tag color={request.overdue ? "red" : "pink"} weight="medium" overflow="keep">
                    {`${request.overdue ? "Overdue · " : "Due "}${formatDayShort(request.dueOn)}`}
                  </Tag>
                  <Text color="tertiary">
                    {[requestLabel(request.number), typeLabel(request.type), request.student?.name]
                      .filter(Boolean)
                      .join(" · ")}
                  </Text>
                </div>
              </div>
            </li>
          );
        })}
      </ul>
      <div>
        <Button variant="link" render={<Link href="/requests" />}>
          Open the request inbox
        </Button>
      </div>
    </Section.Root>
  );
}
