import { PASSWORD_MIN_LENGTH } from "@/lib/auth/password-policy";
import { useEffect, useState, type FormEvent } from "react";
import { useRouter } from "@/lib/nav";

import { AuthContent } from "../../_components/layout/auth-content";
import { AuthInput } from "../../_components/fields/auth-input";
import { AuthPrompt } from "../../_components/layout/auth-prompt";
import { ConsentCheckbox } from "../../_components/fields/legal-agreement";
import { signInWithPassword } from "../../login/_lib/sign-in";
import { acceptInvite, lookupInvite, type Invite } from "../_lib/lookup-invite";
import { Button, Text } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

type State =
  | { phase: "loading" }
  | { phase: "ready"; invite: Invite }
  | { phase: "invalid" }
  | { phase: "expired" }
  | { phase: "error" };

export function ActivateCard({ token }: { token: string }) {
  const router = useRouter();
  const [state, setState] = useState<State>({ phase: "loading" });
  const [name, setName] = useState("");
  const [password, setPassword] = useState("");
  const [agreed, setAgreed] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;

    lookupInvite(token)
      .then((result) => {
        if (!active) return;
        if (result.status === "valid") setState({ phase: "ready", invite: result.invite });
        else if (result.status === "expired") setState({ phase: "expired" });
        else if (result.status === "error") setState({ phase: "error" });
        else setState({ phase: "invalid" });
      })
      .catch(() => {
        if (active) setState({ phase: "error" });
      });

    return () => {
      active = false;
    };
  }, [token, attempt]);

  async function join(invite: Invite, details: { name?: string; password?: string }) {
    await runBusy(async () => {
      setError(null);
      try {
        await acceptInvite(token, details);
        if (details.password) {
          // The account was just made with this password, so sign straight in.
          const outcome = await signInWithPassword(invite.email, details.password);
          router.push(outcome.status === "ok" ? "/dashboard" : "/login");
        } else {
          router.push("/dashboard");
        }
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "We could not add you to the workspace.",
        );
      }
    });
  }

  function handleCreate(event: FormEvent<HTMLFormElement>, invite: Invite) {
    event.preventDefault();
    if (!agreed) return;
    if (name.trim().length < 2) {
      setError("Enter your name.");
      return;
    }
    if (password.length < PASSWORD_MIN_LENGTH) {
      setError(`Use a password with at least ${PASSWORD_MIN_LENGTH} characters.`);
      return;
    }
    void join(invite, { name: name.trim(), password });
  }

  if (state.phase === "loading") {
    return <AuthContent title="Join your workspace" subtitle="Checking your invite…" />;
  }

  if (state.phase === "invalid" || state.phase === "expired") {
    const expired = state.phase === "expired";
    return (
      <AuthContent
        title={expired ? "This invite has expired" : "This invite isn't valid"}
        subtitle={
          expired
            ? "Ask your administrator to send a new invite, then open the link from that email."
            : "Check that you opened the most recent invite link sent to you."
        }
        note={<AuthPrompt prompt="Already joined?" actionLabel="Sign in" href="/login" />}
      />
    );
  }

  if (state.phase === "error") {
    return (
      <AuthContent
        title="Join your workspace"
        subtitle="We couldn't reach Slatepencil. Check your connection and try again."
      >
        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            onClick={() => {
              setState({ phase: "loading" });
              setAttempt((n) => n + 1);
            }}
            width="full"
            type="button"
            variant="solid"
            color="accent"
          >
            Try again
          </Button>
        </div>
      </AuthContent>
    );
  }

  const { invite } = state;
  const heading = `Join ${invite.workspaceName}`;
  const summary = (
    <div
      className={
        "slatepencil-mb_4 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-bdr_md slatepencil-bg-c_background.tertiary slatepencil-px_3 slatepencil-py_2"
      }
    >
      <Text>{invite.email}</Text>
      <Text color="secondary">
        {invite.inviterName ? `Invited by ${invite.inviterName} as ` : "Invited as "}
        {invite.roleLabel}
      </Text>
    </div>
  );

  if (invite.hasAccount) {
    return (
      <AuthContent
        title={heading}
        subtitle="This address already has a Slatepencil account."
        note={<AuthPrompt prompt="Not signed in?" actionLabel="Sign in" href="/login" />}
      >
        {summary}
        <div
          className={
            "slatepencil-pos_relative slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_3"
          }
        >
          {error ? (
            <Text color="danger" role="alert">
              {error}
            </Text>
          ) : null}
          <Button
            width="full"
            type="button"
            variant="solid"
            color="accent"
            loading={busy}
            onClick={() => void join(invite, {})}
          >
            {heading}
          </Button>
        </div>
      </AuthContent>
    );
  }

  return (
    <AuthContent title={heading} subtitle="Create your account to continue.">
      {summary}

      <form
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_100% slatepencil-flex-d_column slatepencil-gap_3"
        }
        onSubmit={(event) => handleCreate(event, invite)}
        noValidate
      >
        <input
          type="text"
          name="username"
          autoComplete="username"
          value={invite.email}
          readOnly
          hidden
          aria-hidden="true"
          tabIndex={-1}
        />
        <AuthInput
          id="activate-name"
          label="Your name"
          name="name"
          autoComplete="name"
          value={name}
          onChange={(value) => {
            setName(value);
            if (error) setError(null);
          }}
        />
        <AuthInput
          id="activate-password"
          label="Create a password"
          type="password"
          name="password"
          autoComplete="new-password"
          placeholder={`At least ${PASSWORD_MIN_LENGTH} characters`}
          value={password}
          error={error}
          onChange={(value) => {
            setPassword(value);
            if (error) setError(null);
          }}
        />

        <ConsentCheckbox
          lead="I have read and agree to the"
          checked={agreed}
          onChange={(next) => setAgreed(next)}
        />

        <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
          <Button
            width="full"
            type="submit"
            variant="solid"
            color="accent"
            loading={busy}
            disabled={!agreed}
          >
            Create account
          </Button>
        </div>
      </form>
    </AuthContent>
  );
}
