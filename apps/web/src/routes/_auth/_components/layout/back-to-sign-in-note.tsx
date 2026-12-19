import { AuthPrompt } from "./auth-prompt";

/** Shared note: the centred link back to sign in. */
export function BackToSignInNote() {
  return <AuthPrompt actionLabel="Back to sign in" href="/login" />;
}
