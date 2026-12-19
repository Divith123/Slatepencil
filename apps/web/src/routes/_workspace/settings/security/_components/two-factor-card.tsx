import { lazy, Suspense, type FormEvent } from "react";

import { AuthInput } from "@/routes/_auth/_components/fields/auth-input";
import { Button, OtpInput, Section, Text } from "@repo/ui";

import { type Enrollment, type PasswordReason } from "./security-shared";

/** Fetched when someone starts setting up a code app: the QR drawing is not needed before that. */
const QRCodeImage = lazy(() =>
  import("react-qr-code").then((module) => ({ default: module.QRCode })),
);

/** Two-step verification: off, asked for a password, showing the code, or already on. */
export function TwoFactorCard({
  enabled,
  enrollment,
  password,
  setPassword,
  passwordReason,
  setPasswordReason,
  code,
  setCode,
  fieldError,
  setFieldError,
  busy,
  confirmEnrollment,
  resetEnrollment,
  startEnrollment,
  disableTwoFactor,
}: {
  enabled: boolean;
  enrollment: Enrollment | null;
  password: string;
  setPassword: (next: string) => void;
  passwordReason: PasswordReason;
  setPasswordReason: (next: PasswordReason) => void;
  code: string;
  setCode: (next: string) => void;
  fieldError: string | null;
  setFieldError: (next: string | null) => void;
  busy: boolean;
  confirmEnrollment: (event: FormEvent) => void;
  resetEnrollment: () => void;
  startEnrollment: (event: FormEvent) => void;
  disableTwoFactor: () => void;
}) {
  return (
    <Section.Root>
      <Section.Header
        title="Two-step verification"
        description="Adds a 6-digit code from your phone to sign-in, so a stolen password is not enough."
      />
      {enrollment ? (
        <form
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
          onSubmit={confirmEnrollment}
        >
          <Text color="secondary">
            Scan the code with 1Password, Google Authenticator, or the authenticator built into your
            phone, then enter the 6-digit code it shows.
          </Text>

          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_flex-start slatepencil-gap_4"
            }
          >
            {/* White on purpose in every scheme: scanners need a light
                  background under the modules, so this one stays a raw white. */}
            <div
              className={
                "slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.medium slatepencil-bg-c_white slatepencil-p_3"
              }
            >
              <Suspense
                fallback={<div className={"slatepencil-w_148px slatepencil-h_148px"} aria-hidden />}
              >
                <QRCodeImage value={enrollment.totpURI} size={148} level="M" />
              </Suspense>
            </div>
            <div
              className={
                "slatepencil-d_flex slatepencil-min-w_224px slatepencil-flex-d_column slatepencil-gap_2"
              }
            >
              <Text weight="semi-bold" color="primary">
                Backup codes
              </Text>
              <Text color="secondary">
                Keep these somewhere safe. Each one works once if you lose your phone.
              </Text>
              <ul
                className={
                  "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_1 slatepencil-bdr_md slatepencil-bg-c_background.secondary slatepencil-p_3"
                }
              >
                {enrollment.backupCodes.map((backupCode) => (
                  <li key={backupCode}>
                    <Text color="primary">{backupCode}</Text>
                  </li>
                ))}
              </ul>
            </div>
          </div>

          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
            <fieldset
              aria-label="Authenticator code"
              className={
                "slatepencil-m_0 slatepencil-d_flex slatepencil-min-w_0px slatepencil-border-style_solid slatepencil-bd-w_0px slatepencil-p_0"
              }
            >
              <OtpInput length={6} value={code} onValueChange={setCode} />
            </fieldset>
            {fieldError ? (
              <Text color="danger" role="alert">
                {fieldError}
              </Text>
            ) : null}
          </div>

          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button onClick={resetEnrollment} disabled={busy} type="button">
              Cancel
            </Button>
            <Button loading={busy} type="submit" variant="solid" color="accent">
              Confirm and finish
            </Button>
          </div>
        </form>
      ) : enabled ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
          <Text color="secondary">
            On. After your password, sign-in asks for the 6-digit code in your authenticator app.
          </Text>
          {passwordReason === "disable" ? (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              <AuthInput
                id="disable-2fa-password"
                label="Account password"
                type="password"
                autoComplete="current-password"
                value={password}
                onChange={setPassword}
                error={fieldError}
              />
              <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
                <Button
                  onClick={() => {
                    setPassword("");
                    setPasswordReason(null);
                    setFieldError(null);
                  }}
                  type="button"
                >
                  Keep it on
                </Button>
                <Button
                  loading={busy}
                  onClick={() => void disableTwoFactor()}
                  type="button"
                  variant="solid"
                  color="danger"
                >
                  Turn off two-step verification
                </Button>
              </div>
            </div>
          ) : (
            <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
              <Button loading={busy} onClick={() => void disableTwoFactor()} type="button">
                Turn off
              </Button>
            </div>
          )}
        </div>
      ) : passwordReason === "enable" ? (
        <form
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={startEnrollment}
        >
          <Text color="secondary">
            Enter your account password to set up your authenticator app.
          </Text>
          <AuthInput
            id="enable-2fa-password"
            label="Account password"
            type="password"
            autoComplete="current-password"
            value={password}
            onChange={setPassword}
            error={fieldError}
          />
          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button
              disabled={busy}
              onClick={() => {
                setPassword("");
                setPasswordReason(null);
                setFieldError(null);
              }}
              type="button"
            >
              Cancel
            </Button>
            <Button loading={busy} type="submit" variant="solid" color="accent">
              Continue
            </Button>
          </div>
        </form>
      ) : (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
          {fieldError ? (
            <Text color="danger" role="alert">
              {fieldError}
            </Text>
          ) : null}
          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
            <Button
              loading={busy}
              onClick={() => {
                setPasswordReason("enable");
                setPassword("");
                setFieldError(null);
              }}
              type="button"
              variant="solid"
              color="accent"
            >
              Turn on two-step verification
            </Button>
          </div>
        </div>
      )}
    </Section.Root>
  );
}
