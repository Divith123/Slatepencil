import { REQUEST_TYPES, REQUEST_TYPE_IDS } from "@/lib/domain/requests";
import {
  Card,
  Heading,
  IconCalendarTime,
  IconCheck,
  IconUsers,
  PageContent,
  PropertyList,
  Section,
  Tag,
  Text,
} from "@repo/ui";

import { usePhrase } from "@/lib/institution/terms-context";
import { DECIDERS, TYPE_ICONS, typeLabel } from "../_lib/presentation";

/**
 * How each type of request is routed: who decides it, how long they have and how it ends. The
 * routing is fixed, so a request always lands with the same people and never in a shared queue.
 */
export function TypesView() {
  const say = usePhrase();
  return (
    <div className={"slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto"}>
      <PageContent>
        <Section.Root>
          <Section.Header
            title="Types of request"
            description={say(
              "Each type goes to the people who already look after that part of the {institution}. An urgent request gets half the time.",
            )}
          />
          <ul
            className={
              "slatepencil-m_0 slatepencil-p_0 slatepencil-li-t_none slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-gap_3 mdDown:slatepencil-grid-tc_minmax(0,_1fr)"
            }
          >
            {REQUEST_TYPE_IDS.map((id) => {
              const type = REQUEST_TYPES[id];
              const Icon = TYPE_ICONS[id];
              return (
                <li key={id} className={"slatepencil-d_flex"}>
                  <Card.Root width="full">
                    <Card.Content>
                      <div
                        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                      >
                        <div
                          className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
                        >
                          <Icon size="var(--t-icon-size-md)" aria-hidden />
                          <Heading level={3} size="sm">
                            {typeLabel(id)}
                          </Heading>
                          {type.confidential ? (
                            <Tag color="gray" weight="medium" overflow="keep">
                              Confidential
                            </Tag>
                          ) : null}
                        </div>
                        <Text color="secondary">{say(type.hint)}</Text>
                        <PropertyList.Root>
                          <PropertyList.Property icon={<IconUsers />} label="Decided by">
                            {DECIDERS[id]}
                          </PropertyList.Property>
                          <PropertyList.Property icon={<IconCalendarTime />} label="Due in">
                            {`${type.serviceDays} ${type.serviceDays === 1 ? "day" : "days"}`}
                          </PropertyList.Property>
                          <PropertyList.Property icon={<IconCheck />} label="Ends">
                            {type.outcome === "decide" ? "Approved or declined" : "Resolved"}
                          </PropertyList.Property>
                        </PropertyList.Root>
                      </div>
                    </Card.Content>
                  </Card.Root>
                </li>
              );
            })}
          </ul>
        </Section.Root>
      </PageContent>
    </div>
  );
}
