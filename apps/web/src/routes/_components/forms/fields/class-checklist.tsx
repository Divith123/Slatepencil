import { Checkbox, Text } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

const ROW =
  "slatepencil-px_3 slatepencil-py_1 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter";

/**
 * The groups of an institution (classes, programmes, courses) as a list of boxes to tick, with a
 * box at the top that ticks them all. Put it in a `DetailSection` titled with the group's name.
 */
export function ClassChecklist({
  classes,
  picked,
  disabled = false,
  onChange,
}: {
  classes: readonly { id: string; name: string }[];
  picked: ReadonlySet<string>;
  disabled?: boolean;
  onChange: (next: Set<string>) => void;
}) {
  const terms = useTerms();
  const all = classes.length > 0 && picked.size === classes.length;

  function toggle(id: string) {
    const next = new Set(picked);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    onChange(next);
  }

  return (
    <>
      <div className={ROW}>
        <Checkbox
          className={"slatepencil-w_100%"}
          disabled={disabled}
          checked={all}
          indeterminate={picked.size > 0 && !all}
          onCheckedChange={() =>
            onChange(all ? new Set() : new Set(classes.map((item) => item.id)))
          }
        >
          <Text render={<span />} weight="medium">
            All {lower(terms.group.many)}
          </Text>
        </Checkbox>
      </div>
      {classes.map((item) => (
        <div key={item.id} className={ROW}>
          <Checkbox
            className={"slatepencil-w_100%"}
            disabled={disabled}
            checked={picked.has(item.id)}
            onCheckedChange={() => toggle(item.id)}
          >
            <Text render={<span />}>{item.name}</Text>
          </Checkbox>
        </div>
      ))}
    </>
  );
}
