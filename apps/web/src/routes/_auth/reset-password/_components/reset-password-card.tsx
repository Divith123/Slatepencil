import { PASSWORD_MIN_LENGTH } from "@/lib/auth/password-policy";
import { useState, type FormEvent } from "react";
import { useRouter, useSearchParams } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { AuthContent } from "../../_components/layout/auth-content";
import { BackToSignInNote } from "../../_components/layout/back-to-sign-in-note";
import { AuthInput } from "../../_components/fields/auth-input";
import { useFieldErrors, type FieldErrors } from "../../_lib/field-errors";
import { Button, Text } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

export function ResetPasswordCard() {
  const router = useRouter();
  const params = useSearchParams();
  const token = params.get("token");
  const linkError = params.get("error");

  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const { setErrors, errorFor, clearError } = useFieldErrors<"password" | "confirm">();
  const [formError, setFormError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [done, setDone] = useState(false);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const next: FieldErrors<"password" | "confirm"> = {};
    if (password.length < PASSWORD_MIN_LENGTH) {
      next.password = `Use at least ${PASSWORD_MIN_LENGTH} characters.`;
    }
    if (password !== confirm) next.confirm = "The passwords don't match.";
    if (Object.keys(next).length > 0) {
      setErrors(next);
      return;
    }

    await runBusy(async () => {
      setErrors({});
      setFormError(null);
      try {
        const { error } = await authClient.resetPassword({
          token: token ?? "",
          newPassword: password,
        });
        if (error) {
          setFormError(
            error.code === "INVALID_TOKEN"
              ? "That link has expired. Request a new one below."
              : "We couldn't update your password. Try again.",
          );
          return;
        }
        setDone(true);
      } catch {
        setFormError("We couldn't reach Slatepencil. Check your connection and try again.");
      }
    });
  }

  if (linkError || !token) {
    return (
      <AuthContent
        title="That link didn't work"
        subtitle={
          linkError
            ? "The reset link is invalid or has expired. Request a new one and use it within the hour."
            : "Open the reset link from your email to set a new password."
        }
        note={<BackToSignInNote />}
      >
        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            onClick={() => router.push("/forgot-password")}
            width="full"
            type="button"
            variant="solid"
            color="accent"
          >
            Send a new link
          </Button>
        </div>
      </AuthContent>
    );
  }

  if (done) {
    return (
      <AuthContent title="Password updated" subtitle="You can now sign in with your new password.">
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
    <AuthContent
      title="Create a new password"
      subtitle="Choose a password you don't use anywhere else."
      note={<BackToSignInNote />}
    >
      <form
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-gap_3"
        }
        onSubmit={handleSubmit}
        noValidate
      >
        <AuthInput
          id="new-password"
          label="New password"
          type="password"
          name="password"
          autoComplete="new-password"
          placeholder={`At least ${PASSWORD_MIN_LENGTH} characters`}
          value={password}
          error={errorFor("password")}
          onChange={(value) => {
            setPassword(value);
            clearError("password");
          }}
        >
          <Text size="sm" color="secondary" className={"slatepencil-ov_hidden"}>
            Use at least {PASSWORD_MIN_LENGTH} characters and don&rsquo;t reuse a password.
          </Text>
        </AuthInput>
        <AuthInput
          id="confirm-password"
          label="Confirm new password"
          type="password"
          name="confirm-password"
          autoComplete="new-password"
          placeholder="Re-enter your new password"
          value={confirm}
          error={errorFor("confirm")}
          onChange={(value) => {
            setConfirm(value);
            clearError("confirm");
          }}
        />

        {formError ? (
          <Text size="sm" color="danger" role="alert" className={"slatepencil-ta_center"}>
            {formError}
          </Text>
        ) : null}

        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button loading={busy} width="full" type="submit" variant="solid" color="accent">
            Update password
          </Button>
        </div>
      </form>
    </AuthContent>
  );
}
