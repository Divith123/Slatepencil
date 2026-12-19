import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { asksConsent, formProblems, publishProblems, type FormDetailDto } from "@/lib/domain/forms";
import {
  Button,
  IconCheckbox,
  IconEdit,
  IconSettings,
  IconUsersGroup,
  IconFile,
  Callout,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EditorFrame } from "@/routes/_components/forms/frames/editor-frame";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { usePageTitle } from "@/lib/shell/page-title";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { draftOf, sameDraft } from "../../_lib/draft";
import {
  closeForm,
  eraseResponses,
  publishForm,
  removeForm,
  reopenForm,
  saveForm,
} from "../../_lib/forms-api";
import { FormAside } from "./form-aside";
import { QuestionsReader } from "./questions-reader";
import { QuestionsSheet } from "./questions-sheet";
import { RecipientsSheet } from "./recipients-sheet";
import { ResponsesSheet } from "./responses-sheet";
import { SettingsSheet } from "./settings-sheet";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";

type Asking = "publish" | "delete" | "erase" | null;

/**
 * One form: where it stands and what can be done to it on the left, and on the right its questions
 * and settings (written together and saved as one), who it went to and what they answered. The
 * words change freely; recipients see only what was last sent.
 */
export function FormPage({
  initial,
  classes,
  members,
  initialTab,
  canErase,
}: {
  initial: FormDetailDto;
  classes: readonly SchoolClass[];
  members: readonly Member[];
  initialTab?: string;
  canErase: boolean;
}) {
  const router = useRouter();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [form, setForm] = useState(initial);
  const [saved, setSaved] = useState(() => draftOf(initial));
  const [draft, setDraft] = useState(saved);
  const [asking, setAsking] = useState<Asking>(null);
  // Bumped when answers are erased, so the sheets that show them ask again.
  const [erased, setErased] = useState(0);
  usePageTitle(form.name);

  const dirty = !sameDraft(draft, saved);
  const sent = form.version > 0;
  const problems = useMemo(() => publishProblems(draft), [draft]);
  const saveBlocked = useMemo(() => formProblems(draft), [draft]);
  const consent = asksConsent(form);

  const adopt = (next: FormDetailDto) => {
    const fresh = draftOf(next);
    setForm(next);
    setSaved(fresh);
    setDraft(fresh);
  };
  const patch = (change: Partial<typeof draft>) =>
    setDraft((current) => ({ ...current, ...change }));

  const run = (action: () => Promise<FormDetailDto>) =>
    runBusy(async () => {
      try {
        adopt(await action());
      } catch (failure) {
        fail(failure);
      } finally {
        setAsking(null);
      }
    });

  const save = () => run(() => saveForm(form.id, draft));
  const publish = () =>
    run(async () => {
      if (dirty) await saveForm(form.id, draft);
      return publishForm(form.id);
    });

  const remove = () =>
    runBusy(async () => {
      try {
        await removeForm(form.id);
        router.push("/forms");
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const erase = () =>
    runBusy(async () => {
      try {
        await eraseResponses(form.id);
        setAsking(null);
        setErased((count) => count + 1);
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const status = dirty
    ? "Changes not saved"
    : form.unpublishedChanges
      ? "Saved. Not sent yet"
      : "Saved";
  const frame = (children: React.ReactNode) => (
    <EditorFrame
      status={status}
      onSubmit={() => {
        if (!busy && dirty && saveBlocked.length === 0) void save();
      }}
      actions={
        <Button
          variant="outline"
          loading={busy}
          disabled={!dirty || saveBlocked.length > 0}
          onClick={() => void save()}
        >
          Save changes
        </Button>
      }
    >
      {children}
    </EditorFrame>
  );

  const tabs = form.canManage
    ? [
        {
          id: "questions",
          label: "Questions",
          icon: IconEdit,
          content: frame(
            <QuestionsSheet
              draft={draft}
              lockedIds={form.lockedQuestionIds}
              problems={form.status === "draft" || form.unpublishedChanges || dirty ? problems : []}
              heading={
                sent ? (
                  <Callout
                    variant="info"
                    width="full"
                    title={`Version ${form.version} is out`}
                    description="What you change reaches no one until you send the changes."
                  />
                ) : null
              }
              onChange={(questions) => patch({ questions })}
            />,
          ),
        },
        {
          id: "settings",
          label: "Settings",
          icon: IconSettings,
          content: frame(
            <SettingsSheet
              draft={draft}
              sent={sent}
              classes={classes}
              members={members}
              onChange={patch}
            />,
          ),
        },
        ...(sent
          ? [
              {
                id: "recipients",
                label: "Recipients",
                icon: IconUsersGroup,
                content: <RecipientsSheet key={erased} formId={form.id} consent={consent} />,
              },
              {
                id: "responses",
                label: "Responses",
                icon: IconFile,
                content: (
                  <ResponsesSheet
                    key={erased}
                    formId={form.id}
                    anonymous={form.anonymous}
                    consent={consent}
                  />
                ),
              },
            ]
          : []),
      ]
    : [
        {
          id: "questions",
          label: "Questions",
          icon: IconCheckbox,
          content: <QuestionsReader questions={form.questions} />,
        },
      ];

  return (
    <>
      <AsideTabsPage
        label="Form"
        initialTab={initialTab}
        aside={
          <FormAside
            form={form}
            busy={busy}
            dirty={dirty}
            blocker={problems[0] ?? null}
            canErase={canErase}
            onPublish={() => setAsking("publish")}
            onClose={() => void run(() => closeForm(form.id))}
            onReopen={() => void run(() => reopenForm(form.id))}
            onDelete={() => setAsking("delete")}
            onErase={() => setAsking("erase")}
          />
        }
        tabs={tabs}
      />
      <ConfirmDialog
        open={asking === "publish"}
        title={sent ? "Send the changes?" : "Send this form?"}
        body={
          sent
            ? "Everyone it is for sees the new version. Answers already given stay, and anyone who agreed to different words is asked again."
            : "It goes to everyone it is for now. Its questions are frozen as version 1; changes after that reach no one until you send them."
        }
        confirmLabel="Send"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void publish()}
      />
      <ConfirmDialog
        open={asking === "delete"}
        title="Delete this form?"
        body={
          form.answered > 0
            ? "Every answer given to it is erased with it. This cannot be undone."
            : "Nobody has answered it. This cannot be undone."
        }
        confirmLabel="Delete"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void remove()}
      />
      <ConfirmDialog
        open={asking === "erase"}
        title="Erase every answer?"
        body="The answers go now instead of when their time is up. Who answered is kept, so nobody is asked twice. This cannot be undone."
        confirmLabel="Erase"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void erase()}
      />
    </>
  );
}
