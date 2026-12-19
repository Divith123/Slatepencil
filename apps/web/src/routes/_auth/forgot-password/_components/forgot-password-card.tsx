import { EMAIL_RE } from "@/lib/forms/email";
import { useState, type FormEvent } from "react";
import { useRouter } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { AuthContent } from "../../_components/layout/auth-content";
import { BackToSignInNote } from "../../_components/layout/back-to-sign-in-note";
import { AuthInput } from "../../_components/fields/auth-input";
import { Button, Callout, Text } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

const EMAIL_ERROR = "Enter a valid email address.";
const NETWORK_ERROR = "We couldn't reach Slatepencil. Check your connection and try again.";

export function ForgotPasswordCard() {
  const router = useRouter();
  const [sent, setSent] = useState(false);
  const [email, setEmail] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [formError, setFormError] = useState<string | null>(null);
  const dismiss = () => setFormError(null);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const value = email.trim();
    if (!EMAIL_RE.test(value)) {
      setError(EMAIL_ERROR);
      return;
    }

    await runBusy(async () => {
      setError(null);
      try {
        // The emailOTP plugin owns the `forgetPassword` client namespace, so the
        // link-based endpoint is called directly. The token returns to this app.
        const { error: requestError } = await authClient.$fetch("/request-password-reset", {
          method: "POST",
          body: {
            email: value,
            redirectTo: `${window.location.origin}/reset-password`,
          },
        });
        if (requestError) {
          setError(NETWORK_ERROR);
          return;
        }
        setEmail(value);
        setSent(true);
      } catch {
        setFormError(NETWORK_ERROR);
      }
    });
  }

  if (sent) {
    return (
      <AuthContent
        title="Check your inbox"
        subtitle={`If ${email} has a Slatepencil password, a reset link is on its way. It expires in an hour.`}
        note={<BackToSignInNote />}
      >
        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            type="button"
            variant="solid"
            color="accent"
            width="full"
            onClick={() => router.push("/login")}
          >
            Back to sign in
          </Button>
        </div>
        <Text
          color="secondary"
          className={"slatepencil-mt_4 slatepencil-d_block slatepencil-ta_center"}
        >
          Signed up with Google or Microsoft? Use that button on the sign-in page instead.
        </Text>
      </AuthContent>
    );
  }

  return (
    <AuthContent
      title="Trouble signing in?"
      subtitle="Enter your email and we'll send a link to set a new password."
      note={<BackToSignInNote />}
    >
      <form
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-ai_center"
        }
        noValidate
        onSubmit={handleSubmit}
      >
        <AuthInput
          id="recover-email"
          className={"slatepencil-mb_3"}
          type="email"
          name="email"
          autoComplete="email"
          autoCapitalize="none"
          spellCheck={false}
          placeholder="Email"
          autoFocus
          value={email}
          error={error}
          onChange={(value) => {
            setEmail(value);
            if (error) setError(null);
          }}
        />
        <div
          className={
            "slatepencil-mt_1 slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_3"
          }
        >
          {formError ? (
            <Callout variant="error" title={formError} width="full" onClose={dismiss} />
          ) : null}
          <Button type="submit" variant="solid" color="accent" width="full" loading={busy}>
            Send reset link
          </Button>
        </div>
      </form>
    </AuthContent>
  );
}
