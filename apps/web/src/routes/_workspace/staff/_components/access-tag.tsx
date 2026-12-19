import { Tag } from "@repo/ui";

import type { StaffAccess } from "../_lib/types";

/** Whether the person can sign in: nothing for someone with no sign-in, a tag for the others. */
export function AccessTag({ access }: { access: StaffAccess }) {
  if (access.state === "member") {
    return (
      <Tag color="green" weight="medium" overflow="keep">
        {`Can sign in · ${access.roleLabel}`}
      </Tag>
    );
  }
  if (access.state === "invited") {
    return (
      <Tag color={access.expired ? "amber" : "pink"} weight="medium" overflow="keep">
        {access.expired ? "Invitation expired" : "Invited"}
      </Tag>
    );
  }
  return null;
}
