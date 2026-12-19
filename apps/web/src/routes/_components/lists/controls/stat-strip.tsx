import { Heading, Text } from "@repo/ui";

export interface Stat {
  label: string;
  value: string;
  /** A line under the figure that puts it in context. */
  hint?: string;
}

/** A row of key figures over a list: what a module holds at a glance. */
export function StatStrip({ stats }: { stats: readonly Stat[] }) {
  return (
    <dl
      className={
        "slatepencil-m_0 slatepencil-d_grid slatepencil-grid-tc_repeat(4,_minmax(0,_1fr)) slatepencil-border-bottom-style_solid slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light mdDown:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
      }
    >
      {stats.map((stat) => (
        <div
          key={stat.label}
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_3 slatepencil-py_3"
          }
        >
          <Text render={<dt />} color="tertiary">
            {stat.label}
          </Text>
          <Heading render={<dd />} level={3} size="md">
            {stat.value}
          </Heading>
          {stat.hint ? (
            <Text render={<dd />} color="tertiary">
              {stat.hint}
            </Text>
          ) : null}
        </div>
      ))}
    </dl>
  );
}
