import { Button, EmptyState, Mascot, type MascotName } from "@repo/ui";

/** A button under the message of an empty list: it goes to a page (`href`) or does something (`onClick`). */
export interface EmptyAction {
  label: string;
  href?: string;
  onClick?: () => void;
}

/**
 * What a page shows while it holds nothing: the character of what is missing, a line about why, and
 * what to do next. The first action is the main one. Actions the viewer may not take can be left
 * out with `false`. The block sits in the middle of the room it is given, across and down.
 */
export function EmptyList({
  mascot,
  title,
  description,
  width = 480,
  actions,
}: {
  /**
   * Choose a character that matches what this list holds.
   * Leave it out when no character means this: a character stands for one thing, and borrowing
   * one that means something else says the wrong thing.
   */
  mascot?: MascotName;
  title: string;
  description: string;
  /** Width of the block in pixels. The description gets half of it, in two lines at most. */
  width?: number;
  actions?: (EmptyAction | false | null | undefined)[];
}) {
  const shown = (actions ?? []).filter((action): action is EmptyAction => Boolean(action));

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-w_100% slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
      }
    >
      <EmptyState.Root width={width}>
        {mascot ? <Mascot name={mascot} size={176} /> : null}
        <EmptyState.Content>
          <EmptyState.Title>{title}</EmptyState.Title>
          <EmptyState.Description>{description}</EmptyState.Description>
        </EmptyState.Content>
        {shown.length > 0 ? (
          <div className={"slatepencil-d_flex slatepencil-gap_2"}>
            {shown.map((action, index) => (
              <Button
                key={action.label}
                href={action.href}
                variant={index === 0 ? "solid" : undefined}
                color={index === 0 ? "accent" : undefined}
                onClick={action.onClick}
              >
                {action.label}
              </Button>
            ))}
          </div>
        ) : null}
      </EmptyState.Root>
    </div>
  );
}
