import { useState } from "react";

import { AuthField } from "../../../_auth/_components/fields/auth-field";
import { hexColor, type ErrorMap } from "../../_lib/institution/validation";
import type { BrandingForm } from "../types";
import { LogoUploader } from "../shared/fields/logo-uploader";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import {
  Button,
  ColorPicker,
  ColorSample,
  Field,
  IconButton,
  Input,
  Link,
  Text,
  THEME_LIGHT,
  ThemeProvider as ScopedThemeProvider,
} from "@repo/ui";
import { useThemePreference } from "@/lib/ui/theme-provider";

/** The default accent is the system's own primary colour (`--t-accent-accent9`). */
const DEFAULT_PRIMARY_COLOR = THEME_LIGHT.accent.accent9;

/** Starting points offered to the wizard; product preset data, not style tokens. */
const COLOUR_PRESETS = [
  DEFAULT_PRIMARY_COLOR,
  "#2F9E44",
  "#F76707",
  "#E03131",
  "#7048E8",
  "#1098AD",
  "#495057",
];

/**
 * The theme generator only understands #rrggbb, while the field accepts short
 * and prefix-less spellings of the same colour. Anything it cannot use (empty,
 * still typing) falls back to the default so the preview never goes blank.
 */
function themeHex(value: string): string {
  const trimmed = value.trim();
  if (trimmed.length === 0 || hexColor(trimmed) !== null) return DEFAULT_PRIMARY_COLOR;
  const digits = trimmed.startsWith("#") ? trimmed.slice(1) : trimmed;
  const full =
    digits.length === 3
      ? digits
          .split("")
          .map((digit) => digit + digit)
          .join("")
      : digits;
  return `#${full}`;
}

interface StepBrandingProps {
  branding: BrandingForm;
  onChange: (patch: Partial<BrandingForm>) => void;
  errors: ErrorMap;
  warnings: ErrorMap;
  institutionName: string;
  onContinue: () => void;
}

export function StepBranding({
  branding,
  onChange,
  errors,
  warnings,
  onContinue,
}: StepBrandingProps) {
  // The message must outlive the flag that triggered it, otherwise the text is
  // empty on the first frame of the close and the panel looks like it vanished.
  const [heldWarning, setHeldWarning] = useState("");
  if (warnings.primaryColor && warnings.primaryColor !== heldWarning) {
    setHeldWarning(warnings.primaryColor);
  }
  const isCustomized = Boolean(branding.primaryColor && branding.primaryColor.trim().length > 0);
  const themedColor = themeHex(branding.primaryColor);
  const { resolved } = useThemePreference();

  function resetColorToDefault() {
    onChange({ primaryColor: "" });
  }

  return (
    <ScopedThemeProvider colorScheme={resolved} overrides={{ "--t-accent-accent9": themedColor }}>
      <StepLayout
        title="Add your branding"
        subtitle="Optional. Empty slots use your institution logo."
        footer={<StepActions onContinue={onContinue} errors={errors} />}
      >
        <section>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_flex-start slatepencil-gap_4"
            }
          >
            <div className={"slatepencil-w_96px"}>
              <LogoUploader
                id="login-logo"
                label="Login page logo"
                value={branding.loginLogo}
                onChange={(value) => onChange({ loginLogo: value })}
              />
            </div>
            <div className={"slatepencil-w_96px"}>
              <LogoUploader
                id="report-card-logo"
                label="Report-card logo"
                value={branding.reportCardLogo}
                onChange={(value) => onChange({ reportCardLogo: value })}
              />
            </div>
            <div className={"slatepencil-w_240px"}>
              <LogoUploader
                id="certificate-header"
                label="Certificate header"
                value={branding.certificateHeader}
                onChange={(value) => onChange({ certificateHeader: value })}
                shape="wide"
              />
            </div>
          </div>
        </section>

        <section>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
            <AuthField id="primaryColor" label="Primary colour" error={errors.primaryColor}>
              <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
                <ColorPicker
                  value={themedColor}
                  onChange={(hex) => onChange({ primaryColor: hex })}
                  presets={COLOUR_PRESETS}
                >
                  <IconButton aria-label="Pick colour" variant="outline">
                    <ColorSample colorName="gray" color={themedColor} variant="circle" />
                  </IconButton>
                </ColorPicker>
                <Input
                  id="primaryColor"
                  className={"slatepencil-w_130px"}
                  value={branding.primaryColor}
                  onValueChange={(value) => onChange({ primaryColor: value })}
                  placeholder={DEFAULT_PRIMARY_COLOR}
                  maxLength={7}
                  aria-invalid={errors.primaryColor ? true : undefined}
                  aria-describedby={
                    errors.primaryColor
                      ? "primaryColor-error"
                      : warnings.primaryColor
                        ? "primaryColor-warning"
                        : undefined
                  }
                />
                {isCustomized ? (
                  <Button onClick={resetColorToDefault} type="button" variant="ghost" size="sm">
                    Reset to default
                  </Button>
                ) : null}
              </div>
            </AuthField>

            {warnings.primaryColor ? (
              <Text size="sm" color="warning" render={<span />} id="primaryColor-warning">
                {heldWarning}
              </Text>
            ) : null}

            <Field.Root className={"slatepencil-d_flex slatepencil-flex-d_column"}>
              <Field.Label nativeLabel={false} render={<span />}>
                Preview
              </Field.Label>
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_4"
                }
              >
                <Button variant="solid" color="accent" type="button">
                  Primary action
                </Button>
                <Link href="#" onClick={(event) => event.preventDefault()}>
                  Example link
                </Link>
              </div>
            </Field.Root>
          </div>
        </section>
      </StepLayout>
    </ScopedThemeProvider>
  );
}
