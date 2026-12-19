import { useRouter } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import {
  AppRailItem,
  Avatar,
  Dropdown,
  IconLock,
  IconLogout,
  IconSparkles,
  IconUser,
  Text,
} from "@repo/ui";

/** Who is signed in, as far as the shell needs to show them. */
export interface ShellUser {
  id: string;
  name: string;
  email: string;
  /** The picture they chose; without one the avatar is generated from their identity. */
  image?: string | null;
}

/** The signed-in person on the rail: their picture, or a generated avatar. */
export function ProfileMenu({ user }: { user: ShellUser }) {
  const router = useRouter();

  async function signOut() {
    await authClient.signOut();
    router.push("/login");
  }

  const avatar = (
    <Avatar
      src={user.image ?? undefined}
      name={user.name}
      colorSeed={user.id}
      size="lg"
      icon={user.name ? undefined : <IconUser size={14} />}
    />
  );

  return (
    <Dropdown.Root type="menu">
      <Dropdown.Trigger render={<AppRailItem label="Profile" leading={avatar} />} />
      <Dropdown.Content side="right" align="end" sideOffset={8} width={260}>
        <Dropdown.Header className={"slatepencil-py_2"}>
          {avatar}
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
            }
          >
            <Dropdown.Title>{user.name}</Dropdown.Title>
            <Text size="sm" color="secondary" weight="regular" overflow="ellipsis">
              {user.email}
            </Text>
          </div>
        </Dropdown.Header>
        <Dropdown.Section>
          <Dropdown.ActionItem
            startIcon={<IconUser size={16} />}
            onClick={() => router.push("/settings/profile")}
          >
            Your profile
          </Dropdown.ActionItem>
          <Dropdown.ActionItem
            startIcon={<IconLock size={16} />}
            onClick={() => router.push("/settings/security")}
          >
            Security
          </Dropdown.ActionItem>
          <Dropdown.ActionItem
            startIcon={<IconSparkles size={16} />}
            onClick={() => router.push("/settings/experience")}
          >
            Experience and theme
          </Dropdown.ActionItem>
        </Dropdown.Section>
        <Dropdown.Separator />
        <Dropdown.Section>
          <Dropdown.ActionItem startIcon={<IconLogout size={16} />} onClick={() => void signOut()}>
            Log out
          </Dropdown.ActionItem>
        </Dropdown.Section>
      </Dropdown.Content>
    </Dropdown.Root>
  );
}
