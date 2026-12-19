import { readFromApi as read } from "@/lib/api/read";

export interface Member {
  id: string;
  name: string;
  email: string;
  image: string | null;
  role: string;
  roleLabel: string;
  joinedAt: string;
  isCurrentUser: boolean;
}

interface RoleMember {
  id: string;
  name: string;
  image: string | null;
}

export interface Role {
  id: string;
  label: string;
  description: string;
  icon: string;
  assignable: boolean;
  permissions: string[];
  memberCount: number;
  members: RoleMember[];
}

export const loadMembers = () =>
  read<Member[]>("/v1/workspace/members", (p) => (p.members as Member[]) ?? [], []);

export const loadRoles = () =>
  read<Role[]>("/v1/workspace/roles", (p) => (p.roles as Role[]) ?? [], []);
