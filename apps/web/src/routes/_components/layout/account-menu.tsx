import { useSoundPreference } from "@repo/ui/utilities";

import { useRouter } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { describeInstitution } from "@/lib/institution";
import { useThemePreference, type ThemePreference } from "@/lib/ui/theme-provider";
import { useWorkspaces, type WorkspaceChoice } from "@/lib/workspace/list";
import { activateWorkspace } from "@/lib/workspace/switch";
import {
  Avatar,
  Dropdown,
  IconCheck,
  IconDeviceDesktop,
  IconDotsVertical,
  IconLogout,
  IconMoon,
  IconPlus,
  IconSettings,
  IconSun,
  LightIconButton,
  type IconComponent,
  useIsMobile,
} from "@repo/ui";

const THEMES: { value: ThemePreference; label: string; icon: IconComponent }[] = [
  { value: "system", label: "System", icon: IconDeviceDesktop },
  { value: "light", label: "Light", icon: IconSun },
  { value: "dark", label: "Dark", icon: IconMoon },
];

/** How wide the menu opens: wide enough for an institution's name and what it is under it. */
export const ACCOUNT_MENU_WIDTH = 300;

/**
 * Pages of the workspace menu in the drawer header, laid out as a list of pages:
 * the workspace with a "more" menu, then Theme, which opens a picker page.
 */
export function AccountMenu({
  workspaceName,
  logoUrl,
  withSettings = true,
}: {
  workspaceName?: string;
  logoUrl?: string | null;
  /** Whether a phone's menu offers the settings screens. A parent has none. */
  withSettings?: boolean;
}) {
  const router = useRouter();
  const sounds = useSoundPreference();
  const isMobile = useIsMobile();
  const fail = useFailureToast();
  const institutions = useWorkspaces();
  const { preference, setPreference } = useThemePreference();
  const current = THEMES.find((theme) => theme.value === preference) ?? THEMES[0];
  const CurrentIcon = current?.icon ?? IconDeviceDesktop;

  async function signOut() {
    await authClient.signOut();
    router.push("/login");
  }

  /** Works in another institution. The page is loaded afresh, so nothing of the last one lingers. */
  async function switchTo(choice: WorkspaceChoice) {
    if (choice.active) return;
    try {
      await activateWorkspace(choice.workspaceId);
      window.location.assign("/dashboard");
    } catch (failure) {
      fail(failure);
    }
  }

  return (
    <>
      <Dropdown.Page id="root">
        <Dropdown.Header>
          <Avatar src={logoUrl ?? undefined} name={workspaceName} />
          <Dropdown.Title>{workspaceName}</Dropdown.Title>
          <Dropdown.Root type="menu">
            <Dropdown.Trigger
              render={
                <LightIconButton size="sm" emphasis="subtle" aria-label="More options">
                  <IconDotsVertical />
                </LightIconButton>
              }
            />
            <Dropdown.Content align="end">
              <Dropdown.Section>
                <Dropdown.ActionItem
                  startIcon={<IconLogout size={16} />}
                  onClick={() => void signOut()}
                >
                  Log out
                </Dropdown.ActionItem>
              </Dropdown.Section>
            </Dropdown.Content>
          </Dropdown.Root>
        </Dropdown.Header>
        <Dropdown.Section label="Institutions" overflow="scroll">
          {institutions.map((choice) => (
            <Dropdown.ActionItem
              key={choice.workspaceId}
              closeOnClick={!choice.active}
              startIcon={<Avatar src={choice.logo ?? undefined} name={choice.name} size="sm" />}
              endIcon={choice.active ? <IconCheck size={16} /> : undefined}
              description={`${describeInstitution(choice.type, choice.institutionKind)} · ${choice.roleLabel}`}
              onClick={() => void switchTo(choice)}
            >
              {choice.name}
            </Dropdown.ActionItem>
          ))}
          <Dropdown.ActionItem
            startIcon={<IconPlus size={16} />}
            onClick={() => router.push("/workspaces/new")}
          >
            Add an institution
          </Dropdown.ActionItem>
        </Dropdown.Section>
        <Dropdown.Separator />
        <Dropdown.Section>
          <Dropdown.ActionItem onClick={() => sounds.setEnabled(!sounds.enabled)}>
            {sounds.enabled ? "Mute interface sounds" : "Enable interface sounds"}
          </Dropdown.ActionItem>
          {isMobile && withSettings ? (
            <Dropdown.ActionItem
              startIcon={<IconSettings size={16} />}
              onClick={() => router.push("/settings/security")}
            >
              Settings
            </Dropdown.ActionItem>
          ) : null}
          <Dropdown.ActionItem
            page="themes"
            startIcon={<CurrentIcon size={16} />}
            description={current?.label}
          >
            Theme
          </Dropdown.ActionItem>
        </Dropdown.Section>
      </Dropdown.Page>
      <Dropdown.Page id="themes" type="picker">
        <Dropdown.Back>Theme</Dropdown.Back>
        <Dropdown.Section>
          {THEMES.map(({ value, label, icon: Icon }) => (
            <Dropdown.OptionItem
              key={value}
              startIcon={<Icon size={16} />}
              selected={preference === value}
              closeOnSelect={false}
              onSelect={() => setPreference(value)}
            >
              {label}
            </Dropdown.OptionItem>
          ))}
        </Dropdown.Section>
      </Dropdown.Page>
    </>
  );
}
