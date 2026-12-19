import { Avatar, OverflowingTextWithTooltip } from "@repo/ui";

/** A person's picture (or coloured initial) and name, for the first field of a row. */
export function PersonName({
  id,
  name,
  image,
}: {
  id: string;
  name: string;
  image?: string | null;
}) {
  return (
    <>
      <Avatar src={image ?? undefined} colorSeed={id} name={name} shape="circle" size="sm" />
      <OverflowingTextWithTooltip text={name} />
    </>
  );
}
