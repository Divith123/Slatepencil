import { Skeleton, Text } from "@repo/ui";

/** What a record panel shows until its record has loaded: grey bars, or why it could not. */
export function PanelPlaceholder({ error }: { error: string | null }) {
  if (error) {
    return (
      <div className={"slatepencil-p_4"}>
        <Text color="danger" role="alert">
          {error}
        </Text>
      </div>
    );
  }
  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_4"}
      aria-busy
    >
      <Skeleton width="55%" height={24} />
      <Skeleton height={16} />
      <Skeleton height={16} />
      <Skeleton height={16} />
      <Skeleton height={16} />
    </div>
  );
}
