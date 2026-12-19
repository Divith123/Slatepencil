import { cx } from "@repo/ui/class-names";
import { Text, useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { useThemePreference, type ThemePreference } from "@/lib/ui/theme-provider";
import { saveTheme } from "../../profile/_lib/profile-api";

const OPTIONS: { value: ThemePreference; label: string }[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];

/** One pane of the mock: a window with a line of type in it, in the scheme `dark` names. */
function Pane({ dark = false }: { dark?: boolean }) {
  return (
    <div
      className={cx(
        "slatepencil-d_flex slatepencil-h_100% slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-bg-c_background.secondary slatepencil-c_font.color.primary",
        dark ? "dark" : "",
      )}
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-h_40px slatepencil-w_64px slatepencil-ai_center slatepencil-jc_center slatepencil-bdr_sm slatepencil-bg-c_background.primary slatepencil-bx-sh_light"
        }
      >
        <Text weight="medium" render={<span />}>
          Aa
        </Text>
      </div>
    </div>
  );
}

/**
 * What one scheme looks like, drawn small: a window with a line of type in it. `dark` paints the
 * mock with the dark tokens even when the app itself is light, so both choices are always shown
 * as themselves.
 */
function Preview({ dark = false, split = false }: { dark?: boolean; split?: boolean }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-h_80px slatepencil-w_100% slatepencil-ov_hidden slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.medium"
      }
    >
      {split ? (
        <>
          <Pane />
          <Pane dark />
        </>
      ) : (
        <Pane dark={dark} />
      )}
    </div>
  );
}

/** The one scheme this device shows: the choice, a picture of it, and a tick when it is the one. */
function ThemeCard({
  option,
  selected,
  onSelect,
}: {
  option: (typeof OPTIONS)[number];
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <label
      className={
        "slatepencil-pos_relative slatepencil-d_flex slatepencil-cursor_pointer slatepencil-flex-d_column slatepencil-gap_2"
      }
    >
      <input
        type="radio"
        name="theme"
        value={option.value}
        checked={selected}
        onChange={onSelect}
        className={
          "slatepencil-pos_absolute slatepencil-w_1px slatepencil-h_1px slatepencil-p_0 slatepencil-m_-1px slatepencil-ov_hidden slatepencil-cp-path_inset(50%) slatepencil-white-space_nowrap slatepencil-bd-w_0"
        }
      />
      <span
        data-selected={selected ? "" : undefined}
        className={
          "slatepencil-pos_relative slatepencil-d_block slatepencil-bdr_md slatepencil-ring-o_2px [&[data-selected]]:slatepencil-ring_{borderWidths.selected}_solid_{colors.accent.accent9} [label:has(input:focus-visible)_>_&]:slatepencil-bx-sh_0_0_0_{borderWidths.focused}_{colors.accent.accent9}"
        }
      >
        {option.value === "light" ? (
          <Preview />
        ) : option.value === "dark" ? (
          <Preview dark />
        ) : (
          <Preview split />
        )}
        {selected ? (
          <span
            className={
              "slatepencil-pos_absolute slatepencil-right_1.5 slatepencil-bottom_1.5 slatepencil-d_flex slatepencil-w_20px slatepencil-h_20px slatepencil-ai_center slatepencil-jc_center slatepencil-bdr_rounded slatepencil-bg-c_accent.accent9 slatepencil-c_font.color.inverted"
            }
            aria-hidden
          >
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none">
              <path
                d="M2.5 6.5L5 9L9.5 3.5"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
          </span>
        ) : null}
      </span>
      <Text size="sm" color="secondary" className={"slatepencil-ta_center"} render={<span />}>
        {option.label}
      </Text>
    </label>
  );
}

/** Light or dark, or whatever the system says — chosen once and kept with the account. */
export function ThemePicker() {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const { preference, setPreference } = useThemePreference();

  async function choose(next: ThemePreference) {
    setPreference(next);
    try {
      await saveTheme(next);
      enqueueToast({ variant: "success", children: "Your theme is saved.", duration: 2000 });
    } catch (failure) {
      fail(failure);
    }
  }

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
      <div role="radiogroup" aria-label="Theme" className={"slatepencil-d_flex slatepencil-gap_4"}>
        {OPTIONS.map((option) => (
          <ThemeCard
            key={option.value}
            option={option}
            selected={preference === option.value}
            onSelect={() => void choose(option.value)}
          />
        ))}
      </div>
      <Text color="tertiary">
        {preference === "system"
          ? "Following what this device says."
          : `Always ${preference === "dark" ? "dark" : "light"}, whichever device you sign in on.`}
      </Text>
    </div>
  );
}
