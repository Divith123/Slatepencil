import { Link } from "@/lib/nav";

import { Card, Heading, Text, type IconComponent } from "@repo/ui";

/**
 * The frame every home-screen widget sits in: a title with the icon that names the module, and a
 * footer line that links to the full screen for the module.
 * It is deliberately thin — the body is whatever the widget passes.
 */
export function WidgetCard({
  title,
  icon: Icon,
  action,
  children,
}: {
  title: string;
  icon: IconComponent;
  /** The right-aligned link to the module's own screen; a widget with nothing to show omits it. */
  action?: { label: string; href: string };
  children: React.ReactNode;
}) {
  return (
    <Card.Root
      width="full"
      className={"slatepencil-d_flex slatepencil-min-h_100% slatepencil-flex-d_column"}
    >
      <Card.Header
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
        }
      >
        <span
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_2"
          }
        >
          <Icon size={16} />
          <Heading level={2} size="sm">
            {title}
          </Heading>
        </span>
        {action ? (
          <Text
            render={<Link href={action.href} />}
            size="sm"
            weight="medium"
            className={"slatepencil-flex-sh_0"}
          >
            {action.label}
          </Text>
        ) : null}
      </Card.Header>
      <Card.Content className={"slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column"}>
        {children}
      </Card.Content>
    </Card.Root>
  );
}
