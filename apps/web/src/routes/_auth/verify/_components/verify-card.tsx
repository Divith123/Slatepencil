import { useEffect, useState, type FormEvent } from "react";
import { useRouter, useSearchParams } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { AuthContent } from "../../_components/layout/auth-content";
import { BackToSignInNote } from "../../_components/layout/back-to-sign-in-note";
import { AuthField } from "../../_components/fields/auth-field";
import { AuthPrompt } from "../../_components/layout/auth-prompt";
import { Button, OtpInput, Text } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

const OTP_LENGTH = 6;
const RESEND_SECONDS = 30;

const ERROR_COPY: Record<string, string> = {
  INVALID_TOKEN: "That code is no longer valid. Send a new one below.",
  TOKEN_EXPIRED: "That code expired. Send a new one below.",
  INVALID_CODE: "That code didn't match. Check it and try again.",
};

export function VerifyCard() {
  const router = useRouter();
  const params = useSearchParams();
  const email = params.get("email");
  const linkError = params.get("error");

  const [code, setCode] = useState("");
  const [error, setError] = useState<string | null>(ERROR_COPY[linkError ?? ""] ?? null);
  const [done, setDone] = useState(false);
  const [busy, runBusy] = useBusy();
  const [secondsLeft, setSecondsLeft] = useState(RESEND_SECONDS);

  useEffect(() => {
    if (secondsLeft <= 0) return;
    const timer = setInterval(() => setSecondsLeft((s) => Math.max(0, s - 1)), 1000);
    return () => clearInterval(timer);
  }, [secondsLeft]);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    if (code.length < OTP_LENGTH) {
      setError(`Enter all ${OTP_LENGTH} digits of the code we sent you.`);
      return;
    }
    if (!email) {
      setError("Open the verification email to use this page.");
      return;
    }

    await runBusy(async () => {
      setError(null);
      try {
        const { error: verifyError } = await authClient.emailOtp.verifyEmail({ email, otp: code });
        if (verifyError) {
          setError(ERROR_COPY[verifyError.code ?? ""] ?? "That code didn't work. Try again.");
          return;
        }
        setDone(true);
      } catch {
        setError("We couldn't reach Slatepencil. Check your connection and try again.");
      }
    });
  }

  async function handleResend() {
    if (secondsLeft > 0 || !email) return;
    await runBusy(async () => {
      try {
        const { error: resendError } = await authClient.emailOtp.sendVerificationOtp({
          email,
          type: "email-verification",
        });
        if (resendError) {
          setError("We couldn't resend the code. Try again in a moment.");
          return;
        }
        setSecondsLeft(RESEND_SECONDS);
        setCode("");
      } catch {
        setError("We couldn't reach Slatepencil. Check your connection and try again.");
      }
    });
  }

  if (done) {
    return (
      <AuthContent
        title="Email verified"
        subtitle={`You're all set, ${email}. Sign in to open your workspace.`}
        note={<BackToSignInNote />}
      >
        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            onClick={() => router.push("/login")}
            width="full"
            type="button"
            variant="solid"
            color="accent"
          >
            Continue to sign in
          </Button>
        </div>
      </AuthContent>
    );
  }

  if (!email) {
    return (
      <AuthContent
        title="Verify your email"
        subtitle="Open the code we emailed you, then come back to this page."
        note={<BackToSignInNote />}
      >
        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            onClick={() => router.push("/login")}
            width="full"
            type="button"
            variant="solid"
            color="accent"
          >
            Back to sign in
          </Button>
        </div>
      </AuthContent>
    );
  }

  return (
    <AuthContent title="Verify your email" subtitle={`Enter the 6-digit code sent to ${email}.`}>
      <form
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_3"
        }
        onSubmit={handleSubmit}
        noValidate
      >
        <AuthField
          id="verify-code"
          label="Verification code"
          error={error}
          className={"slatepencil-w_100%"}
        >
          <fieldset
            id="verify-code"
            aria-label="Verification code"
            aria-describedby={error ? "verify-code-error" : undefined}
            className={
              "slatepencil-m_0 slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-jc_center slatepencil-border-style_solid slatepencil-bd-w_0px slatepencil-p_0"
            }
          >
            <OtpInput
              length={OTP_LENGTH}
              value={code}
              invalid={Boolean(error)}
              onValueChange={(next) => {
                setCode(next);
                if (error) setError(null);
              }}
            />
          </fieldset>
        </AuthField>

        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button loading={busy} width="full" type="submit" variant="solid" color="accent">
            Verify
          </Button>
        </div>
      </form>

      <div
        className={
          "slatepencil-mt_4 slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <Text color="secondary" aria-live="polite" className={"slatepencil-ta_center"}>
          Didn&rsquo;t get the code?{" "}
          {secondsLeft > 0 ? (
            <span>Resend in {secondsLeft}s</span>
          ) : (
            <Button onClick={handleResend} type="button" variant="solid" color="accent" size="sm">
              Resend code
            </Button>
          )}
        </Text>
        <AuthPrompt prompt="Wrong email?" actionLabel="Back to sign in" href="/login" />
      </div>
    </AuthContent>
  );
}
