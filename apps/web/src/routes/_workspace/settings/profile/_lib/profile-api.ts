import { authClient } from "@/lib/auth/client";
import { apiArea } from "@/lib/api/client";
import type { Device, ThemeChoice } from "./types";

const send = apiArea("/v1/profile", "Something went wrong. Try again.");

/** The words the sign-in library gives its failures, said the way the product says things. */
const MESSAGES: Record<string, string> = {
  INVALID_PASSWORD: "That password is not correct.",
  INVALID_OTP: "That code is not right. Check the email and try again.",
  OTP_EXPIRED: "That code has run out. Ask for a new one.",
  TOO_MANY_ATTEMPTS: "Too many wrong codes. Ask for a new one.",
  USER_ALREADY_EXISTS: "Another account already uses that email address.",
  "Email already in use": "Another account already uses that email address.",
  SESSION_NOT_FRESH: "For your security, sign in again before changing this.",
};

type Failure = { code?: string; message?: string } | null | undefined;

/** Throws the library's failure as an error with a message a person can act on. */
function unwrap(error: Failure, fallback: string): void {
  if (!error) return;
  throw new Error(
    MESSAGES[error.code ?? ""] ?? MESSAGES[error.message ?? ""] ?? error.message ?? fallback,
  );
}

export async function saveName(name: string): Promise<void> {
  unwrap((await authClient.updateUser({ name })).error, "Your name could not be saved.");
}

export async function saveTheme(theme: ThemeChoice): Promise<void> {
  unwrap(
    (await authClient.updateUser({ theme } as Parameters<typeof authClient.updateUser>[0])).error,
    "Your choice could not be saved.",
  );
}

export async function uploadPicture(dataUrl: string): Promise<string> {
  const response = await send("/picture", { method: "POST", body: JSON.stringify({ dataUrl }) });
  return ((await response.json()) as { image: string }).image;
}

export async function removePicture(): Promise<void> {
  await send("/picture", { method: "DELETE" });
}

export async function fetchDevices(): Promise<Device[]> {
  return ((await (await send("/devices")).json()) as { devices: Device[] }).devices;
}

export async function signOutDevice(device: Device): Promise<void> {
  // The API revokes by the id the devices list shows: it reads the token from the row and
  // revokes it through the sign-in library, so the cache copy goes with the row. Matching the
  // library's own session list here missed every session the cache had forgotten, and those
  // could never be signed out.
  await send(`/devices/${encodeURIComponent(device.id)}`, { method: "DELETE" });
}

export async function signOutOthers(): Promise<void> {
  await send("/devices/sign-out-others", { method: "POST" });
}

export async function askEmailChange(newEmail: string): Promise<void> {
  unwrap(
    (await authClient.emailOtp.requestEmailChange({ newEmail })).error,
    "The code could not be sent.",
  );
}

export async function confirmEmailChange(newEmail: string, otp: string): Promise<void> {
  unwrap(
    (await authClient.emailOtp.changeEmail({ newEmail, otp })).error,
    "The email could not be changed.",
  );
}

export async function askPasswordReset(email: string): Promise<void> {
  unwrap(
    (await authClient.requestPasswordReset({ email, redirectTo: "/reset-password" })).error,
    "The email could not be sent.",
  );
}

export async function deleteAccount(password: string): Promise<void> {
  unwrap((await authClient.deleteUser({ password })).error, "Your account could not be closed.");
}
