import {
  IconBankCard,
  IconBriefcase,
  IconDoor,
  IconForkKnife,
  IconMortarboard,
  IconShield,
  IconUser,
  IconUserStar,
  type IconComponent,
} from "@repo/ui";

/** The icon for each role the API names. */
const ROLE_ICONS: Record<string, IconComponent> = {
  owner: IconUserStar,
  admin: IconShield,
  teacher: IconMortarboard,
  accountant: IconBankCard,
  "front-desk": IconBriefcase,
  gate: IconDoor,
  canteen: IconForkKnife,
  staff: IconUser,
};

export function roleIcon(key: string): IconComponent {
  return ROLE_ICONS[key] ?? IconUser;
}
