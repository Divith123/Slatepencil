import { authClient } from "@/lib/auth/client";

export interface PasskeyRow {
  id: string;
  name: string | null;
  createdAt: string;
}

export interface SecuritySettingsProps {
  name: string;
  email: string;
  twoFactorEnabled: boolean;
}

export type Enrollment = { totpURI: string; backupCodes: string[] };
export type PasswordReason = "enable" | "disable" | null;

const FACTOR_MESSAGES: Record<string, string> = {
  INVALID_PASSWORD: "That password is not correct.",
  INVALID_CODE: "That code is not right. Check your authenticator app for the current one.",
  TOTP_ALREADY_ENABLED: "Two-step verification is already on.",
  TOTP_NOT_ENABLED: "Two-step verification is already off.",
  TWO_FACTOR_NOT_ENABLED: "Two-step verification is already off.",
  TOTP_NOT_CONFIGURED: "Authenticator codes are not set up for this deployment.",
  UNAUTHORIZED: "Sign in again to manage your security settings.",
  ACCOUNT_TEMPORARILY_LOCKED: "Too many wrong codes. Wait a minute and try again.",
};

export function errorMessage(
  error: { code?: string; message?: string } | null | undefined,
  fallback: string,
): string {
  if (!error) return fallback;
  return FACTOR_MESSAGES[error.code ?? ""] ?? error.message ?? fallback;
}

/** The passkeys of the signed-in account, from better-auth's passkey client. */
export async function readPasskeys(): Promise<PasskeyRow[]> {
  const { data, error } = await authClient.passkey.listUserPasskeys();
  if (error) throw new Error(errorMessage(error, "Your passkeys could not be loaded."));
  return (data ?? []).map((passkey) => ({
    id: passkey.id,
    name: passkey.name ?? null,
    createdAt: new Date(passkey.createdAt).toISOString(),
  }));
}
