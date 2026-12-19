import { useSoundPreference } from "@repo/ui/utilities";
import { Section, SettingsRow } from "@repo/ui";

import { SettingsPage } from "../../_components/settings-page";
import { ThemePicker } from "./theme-picker";

/** How the app looks for this person: light, dark, or whatever the device says. */
export function ExperienceView() {
  const sounds = useSoundPreference();
  return (
    <SettingsPage
      title="Experience"
      description="How the app looks for you, on every device you sign in on"
    >
      <Section.Root>
        <Section.Header title="Appearance" />
        <ThemePicker />
      </Section.Root>
      <Section.Root>
        <Section.Header title="Feedback" />
        <SettingsRow
          description="Play subtle sounds for tabs, settings, dialogs, date pickers and important notifications."
          checked={sounds.enabled}
          onCheckedChange={sounds.setEnabled}
        >
          Interface sounds
        </SettingsRow>
      </Section.Root>
    </SettingsPage>
  );
}
