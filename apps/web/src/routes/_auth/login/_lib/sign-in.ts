import { authClient } from "@/lib/auth/client";

export type SignInOutcome =
  | { status: "ok" }
  | { status: "two-factor" }
  | { status: "unverified"; email: string }
  | { status: "failed"; message: string };

export type SsoOutcome =
  { status: "redirect"; url: string } | { status: "failed"; message: string };

const FAILED_SIGN_IN = "That email and password don't match an account.";
const NETWORK_FAILED = "We couldn't reach Slatepencil. Check your connection and try again.";

function messageFor(code: string | undefined, fallback: string): string {
  switch (code) {
    case "INVALID_EMAIL_OR_PASSWORD":
    case "INVALID_PASSWORD":
    case "INVALID_USERNAME_OR_PASSWORD":
    case "CREDENTIAL_ACCOUNT_NOT_FOUND":
      return FAILED_SIGN_IN;
    case "TOO_MANY_ATTEMPTS_TRY_AGAIN_LATER":
    case "RATE_LIMIT":
      return "Too many attempts. Wait a minute before trying again.";
    case "PROVIDER_NOT_FOUND":
      return "No organization sign-in is set up for that address.";
    default:
      return fallback;
  }
}

function toFailure(error: { code?: string; message?: string } | null, fallback: string) {
  if (error?.code === "FETCH_ERROR" || error?.code === "NETWORK_ERROR") {
    return { status: "failed" as const, message: NETWORK_FAILED };
  }
  return { status: "failed" as const, message: messageFor(error?.code, fallback) };
}

export async function signInWithPassword(email: string, password: string): Promise<SignInOutcome> {
  const { data, error } = await authClient.signIn.email({
    email,
    password,
    rememberMe: true,
  });

  if (error) {
    if (error.code === "EMAIL_NOT_VERIFIED") return { status: "unverified", email };
    return toFailure(error, FAILED_SIGN_IN);
  }
  // The two-factor plugin adds this field without widening the client type.
  if ((data as { twoFactorRedirect?: boolean } | undefined)?.twoFactorRedirect) {
    return { status: "two-factor" };
  }
  return { status: "ok" };
}

export async function verifySecondFactor(
  code: string,
  usingBackupCode: boolean,
): Promise<SignInOutcome> {
  const { error } = usingBackupCode
    ? await authClient.twoFactor.verifyBackupCode({ code })
    : await authClient.twoFactor.verifyTotp({ code });

  if (error) {
    return toFailure(error, "That code didn't work. Check it and try again.");
  }
  return { status: "ok" };
}

export type PasskeyOutcome = { status: "ok" } | { status: "failed"; message: string };

export async function signInWithPasskey(): Promise<PasskeyOutcome> {
  const { error } = await authClient.signIn.passkey();
  if (error) {
    return toFailure(error, "That passkey wasn't accepted on this device.");
  }
  return { status: "ok" };
}

export async function startSsoSignIn(email: string): Promise<SsoOutcome> {
  const { data, error } = await authClient.signIn.sso({
    email,
    callbackURL: `${window.location.origin}/`,
    errorCallbackURL: `${window.location.origin}/login`,
  });

  if (error) {
    return toFailure(error, "No organization sign-in is set up for that address.");
  }
  if (data?.url) return { status: "redirect", url: data.url };
  return { status: "failed", message: "No organization sign-in is set up for that address." };
}
