import type { SecurityEventEntry } from "@/lib/domain/security";

import { readFromApi as read } from "@/lib/api/read";
import type { Member } from "@/lib/directory/members";
import type { Invitation } from "./types";

export const loadMember = (id: string) =>
  read<Member | null>(
    `/v1/workspace/members/${encodeURIComponent(id)}`,
    (p) => (p.member as Member) ?? null,
    null,
  );

export const loadInvitations = () =>
  read<Invitation[]>("/v1/workspace/invitations", (p) => (p.invitations as Invitation[]) ?? [], []);

export const loadSecurityEvents = () =>
  read<SecurityEventEntry[]>(
    "/v1/security/events",
    (p) => (p.events as SecurityEventEntry[]) ?? [],
    [],
  );
