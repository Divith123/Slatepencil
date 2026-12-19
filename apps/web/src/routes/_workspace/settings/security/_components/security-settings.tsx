import { useEffect, useState, type FormEvent } from "react";
import { useRouter } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { Button, Callout, Section } from "@repo/ui";

import { SettingsPage } from "../../_components/settings-page";
import { PasskeysCard } from "./passkeys-card";
import {
  errorMessage,
  readPasskeys,
  type Enrollment,
  type PasskeyRow,
  type PasswordReason,
  type SecuritySettingsProps,
} from "./security-shared";
import { TwoFactorCard } from "./two-factor-card";
import { useBusy } from "@/lib/ui/busy";

export function SecuritySettings({ name, email, twoFactorEnabled }: SecuritySettingsProps) {
  const router = useRouter();

  const [enabled, setEnabled] = useState(twoFactorEnabled);
  const [enrollment, setEnrollment] = useState<Enrollment | null>(null);
  const [password, setPassword] = useState("");
  const [passwordReason, setPasswordReason] = useState<PasswordReason>(null);
  const [code, setCode] = useState("");
  const [fieldError, setFieldError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [passkeys, setPasskeys] = useState<PasskeyRow[]>([]);
  const [notice, setNotice] = useState<{ type: "success" | "error"; text: string } | null>(null);

  useEffect(() => {
    let alive = true;
    readPasskeys().then(
      (rows) => {
        if (alive) setPasskeys(rows);
      },
      (failure: unknown) => {
        if (!alive) return;
        const text = failure instanceof Error ? failure.message : "Passkeys could not be loaded.";
        setNotice({ type: "error", text });
      },
    );
    return () => {
      alive = false;
    };
  }, []);

  function resetEnrollment() {
    setEnrollment(null);
    setPassword("");
    setPasswordReason(null);
    setCode("");
    setFieldError(null);
  }

  async function startEnrollment(event: FormEvent) {
    event.preventDefault();
    if (!password) {
      setFieldError("Enter your account password.");
      return;
    }
    await runBusy(async () => {
      setFieldError(null);
      const result = await authClient.twoFactor.enable({ method: "totp", password });

      if (result.error) {
        if (result.error.code === "INVALID_PASSWORD") {
          setFieldError("That password is not correct.");
          return;
        }
        setFieldError(errorMessage(result.error, "Two-step verification could not be turned on."));
        return;
      }
      if (result.data?.method !== "totp") {
        setFieldError("Authenticator codes are not available for this account.");
        return;
      }

      setPassword("");
      setPasswordReason(null);
      setEnrollment({ totpURI: result.data.totpURI, backupCodes: result.data.backupCodes });
    });
  }

  async function confirmEnrollment(event: FormEvent) {
    event.preventDefault();
    if (code.length < 6) {
      setFieldError("Enter the 6-digit code from your authenticator app.");
      return;
    }
    await runBusy(async () => {
      setFieldError(null);
      const { error } = await authClient.twoFactor.verifyTotp({ code, trustDevice: false });

      if (error) {
        setFieldError(errorMessage(error, "That code was not accepted."));
        return;
      }

      resetEnrollment();
      setEnabled(true);
      router.refresh();
      setNotice({ type: "success", text: "Two-step verification is on." });
    });
  }

  async function disableTwoFactor() {
    await runBusy(async () => {
      setFieldError(null);
      const result =
        passwordReason === "disable" && password
          ? await authClient.twoFactor.disable({ password })
          : await authClient.twoFactor.disable({});

      if (result.error) {
        if (result.error.code === "INVALID_PASSWORD") {
          setPasswordReason("disable");
          setFieldError("Enter your account password to turn this off.");
          return;
        }
        setFieldError(errorMessage(result.error, "Two-step verification could not be turned off."));
        return;
      }

      setPassword("");
      setPasswordReason(null);
      setEnabled(false);
      router.refresh();
      setNotice({ type: "success", text: "Two-step verification is off." });
    });
  }

  async function addPasskey() {
    await runBusy(async () => {
      const { error } = await authClient.passkey.addPasskey({ name: "Passkey" });

      if (error) {
        setNotice({
          type: "error",
          text: errorMessage(error, "This browser could not create a passkey."),
        });
        return;
      }
      setPasskeys(await readPasskeys());
      setNotice({ type: "success", text: "Passkey added." });
    });
  }

  async function removePasskey(id: string) {
    const { error } = await authClient.passkey.deletePasskey({ id });
    if (error) {
      setNotice({ type: "error", text: errorMessage(error, "That passkey could not be removed.") });
      return;
    }
    setPasskeys(await readPasskeys());
  }

  async function signOut() {
    await authClient.signOut();
    // Tab-scoped drafts (such as an unfinished onboarding) belong to the person who just left.
    window.sessionStorage.clear();
    router.replace("/login");
  }

  return (
    <SettingsPage title="Security" description={`${name} · ${email}`}>
      {notice ? (
        <Callout variant={notice.type} title={notice.text} onClose={() => setNotice(null)} />
      ) : null}

      <TwoFactorCard
        enabled={enabled}
        enrollment={enrollment}
        password={password}
        setPassword={setPassword}
        passwordReason={passwordReason}
        setPasswordReason={setPasswordReason}
        code={code}
        setCode={setCode}
        fieldError={fieldError}
        setFieldError={setFieldError}
        busy={busy}
        confirmEnrollment={confirmEnrollment}
        resetEnrollment={resetEnrollment}
        startEnrollment={startEnrollment}
        disableTwoFactor={disableTwoFactor}
      />

      <PasskeysCard
        passkeys={passkeys}
        busy={busy}
        addPasskey={() => void addPasskey()}
        removePasskey={(id) => void removePasskey(id)}
      />

      <Section.Root>
        <Section.Header title="Session" description={`Signed in as ${email}.`} />
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
          <Button onClick={() => void signOut()} type="button">
            Sign out
          </Button>
        </div>
      </Section.Root>
    </SettingsPage>
  );
}
