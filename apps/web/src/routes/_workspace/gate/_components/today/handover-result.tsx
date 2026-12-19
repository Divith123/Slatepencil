import { Callout } from "@repo/ui";

import type { LookupDto, ReleaseResultDto } from "@/lib/domain/gate";

/**
 * What came of a handover, in words that cannot be misread, and kept on screen until the officer
 * dismisses it: a handover is not something to have flashed past in a toast. A hold says plainly
 * not to hand the child over.
 */
export function HandoverResult({
  result,
  child,
  onClose,
}: {
  result: ReleaseResultDto;
  child: LookupDto;
  onClose: () => void;
}) {
  return result.outcome === "released" ? (
    <Callout
      variant="success"
      width="full"
      title={`${child.name}: ${result.message}`}
      closeLabel="Done"
      onClose={onClose}
    />
  ) : (
    <Callout
      variant="error"
      width="full"
      title={`${child.name}: do not hand over`}
      description={result.message}
      closeLabel="Understood"
      onClose={onClose}
    />
  );
}
