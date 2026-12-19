import { readAsDataUrl } from "@repo/ui/utilities";

import { useEffect, useRef, useState, type FormEvent } from "react";
import { Link } from "@/lib/nav";

import {
  Button,
  Card,
  Field,
  IconChevronRight,
  IconLock,
  IconMail,
  Input,
  Section,
  Status,
  Text,
  Upload,
} from "@repo/ui";

import { ImageCropDialog } from "@/routes/_components/dialogs/image-crop-dialog.lazy";
import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import {
  askEmailChange,
  askPasswordReset,
  confirmEmailChange,
  removePicture,
  saveName,
  uploadPicture,
} from "../_lib/profile-api";
import type { Profile } from "../_lib/types";
import { PICTURE_ACCEPT, PICTURE_MAX_BYTES, useSaving } from "./profile-shared";

export function PictureSection({
  profile,
  onSaved,
}: {
  profile: Profile;
  onSaved: (image: string | null) => void;
}) {
  const saving = useSaving();
  const [problem, setProblem] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [cropSource, setCropSource] = useState<string | null>(null);

  async function chosen(file: File, signal?: AbortSignal) {
    setProblem(null);
    // The picture is framed before it is sent, so what is saved is what was seen.
    const source = await readAsDataUrl(file, signal);
    if (!signal?.aborted) setCropSource(source);
  }

  async function applyCrop(dataUrl: string) {
    setCropSource(null);
    await saving.save(async () => {
      onSaved(await uploadPicture(dataUrl));
    }, "Your picture is saved.");
  }

  async function remove() {
    const gone = await saving.save(async () => {
      await removePicture();
      onSaved(null);
    }, "Your picture is removed.");
    if (gone) setAsking(false);
  }

  return (
    <Section.Root>
      <Section.Header title="Picture" description="Shown beside your name across the app" />
      <div className={"slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_4"}>
        <Upload
          accept={PICTURE_ACCEPT}
          maxFileSize={PICTURE_MAX_BYTES}
          aria-label="Profile picture"
          previewUrl={profile.image}
          disabled={saving.busy}
          onFile={chosen}
          onRemove={profile.image ? () => setAsking(true) : undefined}
        />
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_2"
          }
        >
          <Text color="secondary">
            {profile.image ? "Replace or remove your picture." : "Add a picture of yourself."}
          </Text>
          <Text color="tertiary">
            A PNG, JPEG or WebP up to 1 MB. You can crop it before it is saved.
          </Text>
          {problem ? (
            <Text color="danger" role="alert">
              {problem}
            </Text>
          ) : null}
        </div>
      </div>
      {cropSource ? (
        <ImageCropDialog
          src={cropSource}
          shape="square"
          subject="your picture"
          onApply={(dataUrl) => void applyCrop(dataUrl)}
          onCancel={() => setCropSource(null)}
        />
      ) : null}
      <ConfirmDialog
        open={asking}
        title="Remove your picture?"
        body="Your generated avatar is shown until you add another picture."
        confirmLabel="Remove picture"
        tone="danger"
        busy={saving.busy}
        onCancel={() => setAsking(false)}
        onConfirm={() => void remove()}
      />
    </Section.Root>
  );
}

/**
 * The name this person goes by. It saves itself a moment after they stop typing, so there is no
 * button to remember.
 */
export function NameSection({
  profile,
  onSaved,
}: {
  profile: Profile;
  onSaved: (name: string) => void;
}) {
  const saving = useSaving();
  const [name, setName] = useState(profile.name);
  const [waiting, setWaiting] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  useEffect(() => () => clearTimeout(timer.current), []);

  function change(value: string) {
    setName(value);
    clearTimeout(timer.current);
    const next = value.trim();
    const changed = next !== "" && next !== profile.name;
    setWaiting(changed);
    if (!changed) return;
    timer.current = setTimeout(() => {
      void saving
        .save(async () => {
          await saveName(next);
          onSaved(next);
        }, "Your name is saved.")
        .finally(() => setWaiting(false));
    }, 500);
  }

  return (
    <Section.Root>
      <Section.Header title="Name" description="As it will be displayed across the app" />
      <Field.Root>
        <Field.Label htmlFor="profile-name">Name</Field.Label>
        <Input
          id="profile-name"
          autoComplete="name"
          maxLength={80}
          value={name}
          onValueChange={change}
        />
      </Field.Root>
      {waiting ? <Text color="tertiary">Saving…</Text> : null}
    </Section.Root>
  );
}

/** Where the email address stands, and the two steps it takes to change it. */
export function EmailSection({
  profile,
  onSaved,
}: {
  profile: Profile;
  onSaved: (email: string) => void;
}) {
  const saving = useSaving();
  const [editing, setEditing] = useState(false);
  const [next, setNext] = useState("");
  const [code, setCode] = useState("");
  const [sent, setSent] = useState(false);

  function cancel() {
    setEditing(false);
    setSent(false);
    setNext("");
    setCode("");
  }

  async function send(event: FormEvent) {
    event.preventDefault();
    const wanted = next.trim();
    if (wanted === "" || wanted === profile.email) return;
    if (await saving.save(() => askEmailChange(wanted), "A code was sent to your new address.")) {
      setSent(true);
    }
  }

  async function confirm(event: FormEvent) {
    event.preventDefault();
    if (code.trim() === "") return;
    if (
      await saving.save(async () => {
        await confirmEmailChange(next.trim(), code.trim());
        onSaved(next.trim());
      }, "Your email is changed.")
    ) {
      cancel();
    }
  }

  return (
    <Section.Root>
      <Section.Header title="Email" description="The email you sign in with" />
      {!editing ? (
        <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
          <IconMail size="var(--t-icon-size-md)" />
          <Text className={"slatepencil-min-w_0px slatepencil-flex_1"} render={<span />}>
            {profile.email}
          </Text>
          <Button size="sm" variant="outline" onClick={() => setEditing(true)}>
            Change
          </Button>
        </div>
      ) : !sent ? (
        <form
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={send}
        >
          <Field.Root>
            <Field.Label htmlFor="profile-email">New email address</Field.Label>
            <Input
              id="profile-email"
              type="email"
              autoComplete="email"
              value={next}
              onValueChange={setNext}
              placeholder="name@example.com"
            />
          </Field.Root>
          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button type="button" disabled={saving.busy} onClick={cancel}>
              Cancel
            </Button>
            <Button
              type="submit"
              variant="solid"
              color="accent"
              loading={saving.busy}
              disabled={next.trim() === "" || next.trim() === profile.email}
            >
              Send a code
            </Button>
          </div>
        </form>
      ) : (
        <form
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={confirm}
        >
          <Text color="secondary">{`Enter the 6-digit code sent to ${next.trim()}.`}</Text>
          <Field.Root>
            <Field.Label htmlFor="profile-otp">Code</Field.Label>
            <Input
              id="profile-otp"
              inputMode="numeric"
              autoComplete="one-time-code"
              maxLength={6}
              value={code}
              onValueChange={setCode}
            />
          </Field.Root>
          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button type="button" disabled={saving.busy} onClick={cancel}>
              Cancel
            </Button>
            <Button
              type="submit"
              variant="solid"
              color="accent"
              loading={saving.busy}
              disabled={code.trim() === ""}
            >
              Change email
            </Button>
          </div>
        </form>
      )}
    </Section.Root>
  );
}

/** Two-step verification stands where it is managed: the security screen. */
export function TwoFactorSection({ enabled }: { enabled: boolean }) {
  return (
    <Section.Root>
      <Section.Header
        title="Two-step verification"
        description="Adds a code from your phone to sign-in, so a stolen password is not enough"
      />
      <Link
        href="/settings/security"
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3 slatepencil-c_inherit slatepencil-td_none"
        }
      >
        <Card.Root width="full">
          <Card.Content>
            <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
              <IconLock size="var(--t-icon-size-md)" />
              <Text
                className={"slatepencil-min-w_0px slatepencil-flex_1"}
                weight="medium"
                render={<span />}
              >
                Authenticator app
              </Text>
              <Status color={enabled ? "turquoise" : "gray"}>{enabled ? "Active" : "Off"}</Status>
              <IconChevronRight size="var(--t-icon-size-md)" />
            </div>
          </Card.Content>
        </Card.Root>
      </Link>
    </Section.Root>
  );
}

/** A way back in when the password is gone: the link comes to this address. */
export function PasswordSection({ profile }: { profile: Profile }) {
  const saving = useSaving();

  if (!profile.hasPassword) return null;

  return (
    <Section.Root>
      <Section.Header
        title="Password"
        description="Receive an email with a link to choose a new password"
      />
      <div>
        <Button
          type="button"
          variant="outline"
          loading={saving.busy}
          onClick={() =>
            void saving.save(
              () => askPasswordReset(profile.email),
              "A link to choose a new password is on its way.",
            )
          }
        >
          Send the link
        </Button>
      </div>
    </Section.Root>
  );
}
