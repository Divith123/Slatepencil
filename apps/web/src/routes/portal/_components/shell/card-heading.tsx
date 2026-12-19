import { Heading, Tag, Text, type TagProps } from "@repo/ui";

/** The top of a portal card: what it is and a line about it on the left, where it stands on the right. */
export function CardHeading({
  title,
  about,
  tag,
}: {
  title: string;
  about: string;
  tag: { label: string; color: TagProps["color"] };
}) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1"
        }
      >
        <Heading level={3} size="md">
          {title}
        </Heading>
        <Text color="tertiary">{about}</Text>
      </div>
      <Tag color={tag.color} weight="medium" overflow="keep">
        {tag.label}
      </Tag>
    </div>
  );
}
