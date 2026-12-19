import { EMAIL_RE } from "@/lib/forms/email";
import { useState, type FormEvent } from "react";
import { useRouter } from "@/lib/nav";

import { AuthContent } from "../../_components/layout/auth-content";
import { AuthField } from "../../_components/fields/auth-field";
import { AuthInput } from "../../_components/fields/auth-input";
import { FooterNote } from "../../_components/layout/footer-note";
import { LegalAgreement } from "../../_components/fields/legal-agreement";
import { OrDivider, SocialProviderButtons } from "../../_components/providers/sso-buttons";
import { useFieldErrors, type FieldErrors } from "../../_lib/field-errors";
import type { AuthMeta } from "@/lib/auth/meta";
import { Button, Callout, IconCloud, Link, OtpInput } from "@repo/ui";

import {
  signInWithPasskey,
  signInWithPassword,
  startSsoSignIn,
  verifySecondFactor,
  type SignInOutcome,
} from "../_lib/sign-in";
import { useBusy } from "@/lib/ui/busy";

type Step = "form" | "totp";
type FieldKey = "email" | "password" | "code";
type FailureTarget = "code" | "form";

const BACKUP_CODE_HINT = "Enter one of the backup codes you saved when you turned on 2FA.";

export function SignInCard({ meta }: { meta: AuthMeta }) {
  const router = useRouter();
  const [step, setStep] = useState<Step>("form");
  const [busy, runBusy] = useBusy();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const { setErrors, errorFor, clearError } = useFieldErrors<FieldKey>();
  const [secondFactor, setSecondFactor] = useState<"totp" | "backup">("totp");
  const [formError, setFormError] = useState<string | null>(null);
  const dismiss = () => setFormError(null);
  const [code, setCode] = useState("");

  function resetToForm() {
    setFormError(null);
    setStep("form");
    setPassword("");
    setCode("");
    setErrors({});
    setSecondFactor("totp");
  }

  async function handleOutcome(outcome: SignInOutcome, failed: FailureTarget): Promise<void> {
    if (outcome.status === "ok") {
      router.push("/dashboard");
      return;
    }
    if (outcome.status === "two-factor") {
      setStep("totp");
      setCode("");
      return;
    }
    if (outcome.status === "unverified") {
      router.push(`/verify?email=${encodeURIComponent(outcome.email)}`);
      return;
    }
    if (failed === "code") setErrors({ code: outcome.message });
    else setFormError(outcome.message);
  }

  async function run(action: () => Promise<SignInOutcome>, failed: FailureTarget) {
    await runBusy(async () => {
      setErrors({});
      setFormError(null);
      try {
        await handleOutcome(await action(), failed);
      } catch {
        setFormError("We couldn't reach Slatepencil. Try again.");
      }
    });
  }

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const value = email.trim();
    const next: FieldErrors<FieldKey> = {};
    if (!EMAIL_RE.test(value)) next.email = "Enter a valid email address.";
    if (!password) next.password = "Enter your password to continue.";
    if (Object.keys(next).length > 0) {
      setErrors(next);
      setFormError(null);
      return;
    }
    setEmail(value);
    void run(() => signInWithPassword(value, password), "form");
  }

  async function handlePasskey() {
    await runBusy(async () => {
      try {
        const outcome = await signInWithPasskey();
        if (outcome.status === "ok") {
          router.push("/dashboard");
        } else {
          setFormError(outcome.message);
        }
      } catch {
        setFormError("We couldn't reach Slatepencil. Try again.");
      }
    });
  }

  async function handleSso() {
    const value = email.trim();
    if (!EMAIL_RE.test(value)) {
      setErrors({ email: "Enter your work email to continue with your organization." });
      return;
    }
    await runBusy(async () => {
      setErrors({});
      setFormError(null);
      try {
        const outcome = await startSsoSignIn(value);
        if (outcome.status === "redirect") {
          window.location.href = outcome.url;
        } else {
          setErrors({ email: outcome.message });
        }
      } catch {
        setFormError("We couldn't reach Slatepencil. Try again.");
      }
    });
  }

  const note = (
    <>
      {step === "totp" ? null : (
        <>
          <FooterNote size="sm">
            <LegalAgreement lead="By using Slatepencil, you agree to the" />
          </FooterNote>
          <FooterNote size="sm">
            Slatepencil is built on{" "}
            <span className={"slatepencil-white-space_nowrap"}>open-source</span> software.{" "}
            <Link href="/credits" underline="always">
              See the credits.
            </Link>
          </FooterNote>
        </>
      )}
    </>
  );

  if (step === "totp") {
    const isBackup = secondFactor === "backup";
    return (
      <AuthContent
        title="Two-step verification"
        subtitle={
          isBackup ? BACKUP_CODE_HINT : `Enter the code from your authenticator app for ${email}.`
        }
        note={note}
      >
        <form
          className={
            "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_3"
          }
          onSubmit={(event) => {
            event.preventDefault();
            if (code.length < 6) {
              setErrors({ code: isBackup ? BACKUP_CODE_HINT : "Enter all 6 digits of the code." });
              return;
            }
            void run(() => verifySecondFactor(code, isBackup), "code");
          }}
          noValidate
        >
          <AuthField
            id={isBackup ? "login-backup-code" : "login-code"}
            label={isBackup ? "Backup code" : "Authentication code"}
            error={errorFor("code")}
            className={"slatepencil-w_100%"}
          >
            {isBackup ? (
              <AuthInput
                id="login-backup-code"
                name="one-time-code"
                autoComplete="one-time-code"
                placeholder="Backup code"
                autoFocus
                value={code}
                onChange={(value) => {
                  setCode(value.trim());
                  clearError("code");
                }}
              />
            ) : (
              <fieldset
                id={isBackup ? "login-backup-code" : "login-code"}
                aria-label="Authentication code"
                className={
                  "slatepencil-m_0 slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-jc_center slatepencil-border-style_solid slatepencil-bd-w_0px slatepencil-p_0"
                }
              >
                <OtpInput
                  length={6}
                  value={code}
                  invalid={Boolean(errorFor("code"))}
                  onValueChange={(value) => {
                    setCode(value);
                    clearError("code");
                  }}
                />
              </fieldset>
            )}
          </AuthField>

          {formError ? (
            <Callout variant="error" title={formError} width="full" onClose={dismiss} />
          ) : null}

          <div className={"slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column"}>
            <Button type="submit" variant="solid" color="accent" width="full" loading={busy}>
              Verify
            </Button>
          </div>
        </form>

        <div
          className={"slatepencil-mt_4 slatepencil-d_flex slatepencil-jc_center slatepencil-gap_2"}
        >
          <Button
            type="button"
            variant="ghost"
            onClick={() => {
              setSecondFactor(isBackup ? "totp" : "backup");
              setCode("");
              setErrors({});
            }}
          >
            {isBackup ? "Use my authenticator app" : "Use a backup code"}
          </Button>
          <Button type="button" variant="ghost" onClick={resetToForm}>
            Back to sign in
          </Button>
        </div>
      </AuthContent>
    );
  }

  return (
    <AuthContent
      title="Welcome to Slatepencil!"
      subtitle={
        <>
          {"Don't have an account? "}
          <Link href="/signup" underline="always">
            Sign up
          </Link>
        </>
      }
      note={note}
    >
      <>
        <form
          className={
            "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-ai_center"
          }
          onSubmit={handleSubmit}
          noValidate
        >
          <AuthInput
            id="login-email"
            className={"slatepencil-mb_4"}
            label="Email"
            type="email"
            name="email"
            autoComplete="email"
            autoCapitalize="none"
            spellCheck={false}
            placeholder="Enter your email address"
            autoFocus
            value={email}
            error={errorFor("email")}
            onChange={(value) => {
              setEmail(value);
              clearError("email");
            }}
          />
          <AuthInput
            id="login-password"
            className={"slatepencil-mb_4"}
            label="Password"
            type="password"
            name="password"
            autoComplete="current-password"
            placeholder="Enter your password"
            value={password}
            error={errorFor("password")}
            onChange={(value) => {
              setPassword(value);
              clearError("password");
            }}
          />
          <div
            className={
              "slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_3"
            }
          >
            {formError ? (
              <Callout variant="error" title={formError} width="full" onClose={dismiss} />
            ) : null}
            <Button type="submit" variant="solid" color="accent" width="full" loading={busy}>
              Sign in
            </Button>
          </div>
        </form>

        <div className={"slatepencil-mt_4 slatepencil-d_flex slatepencil-jc_center"}>
          <Link href="/forgot-password" underline="always">
            Forgot Password?
          </Link>
        </div>

        <OrDivider label="Or sign in with" />

        <SocialProviderButtons
          iconOnly
          afterBrands={
            meta.sso ? (
              <Button
                type="button"
                width="full"
                aria-label="Continue with SSO"
                startIcon={
                  <span aria-hidden="true" className={"slatepencil-d_inline-flex"}>
                    <IconCloud size={20} />
                  </span>
                }
                onClick={handleSso}
              />
            ) : null
          }
        />

        {meta.passkey ? (
          <div className={"slatepencil-mt_3 slatepencil-d_flex slatepencil-jc_center"}>
            <Button type="button" variant="ghost" onClick={handlePasskey}>
              Sign in with a passkey
            </Button>
          </div>
        ) : null}
      </>
    </AuthContent>
  );
}
