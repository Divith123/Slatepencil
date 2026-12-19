import { useMemo, useState } from "react";

import {
  answerProblems,
  cleanAnswers,
  describeRetention,
  type Answer,
  type Answers,
  type PortalFormDto,
} from "@/lib/domain/forms";
import {
  Button,
  Checkbox,
  Heading,
  Callout,
  PageContent,
  Radio,
  RadioGroup,
  Section,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { answerForm, withdrawConsent } from "../../_lib/forms-api";
import { PORTAL_STATE } from "./forms-view";
import { QuestionField } from "./question-field";

/**
 * One form for one child: why the school asks, what it asks, and what is agreed to. Consent is a
 * choice of its own and is asked before anything else. Where the form allows it, answers can be
 * changed later, and consent can always be taken back.
 */
export function FormAnswer({ initial }: { initial: PortalFormDto }) {
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [form, setForm] = useState(initial);
  const [answers, setAnswers] = useState<Answers>(initial.answers);
  const [agrees, setAgrees] = useState<boolean | null>(
    initial.consent === "given" ? true : initial.consent === "declined" ? false : null,
  );
  const [tried, setTried] = useState(false);
  const [sent, setSent] = useState(false);
  const [withdrawing, setWithdrawing] = useState(false);

  const asks = form.consentText.trim() !== "";
  const isConsentForm = form.kind === "consent";
  const declining = isConsentForm && agrees === false;
  const problems = useMemo(
    () => (declining ? [] : answerProblems(form.questions, answers)),
    [declining, form.questions, answers],
  );
  const errorOf = (id: string) =>
    tried ? (problems.find((one) => one.id === id)?.message ?? null) : null;
  const needsConsent = asks && agrees === null;
  const blockedByConsent = asks && !isConsentForm && agrees !== true;

  const change = (id: string, next: Answer | undefined) =>
    setAnswers((current) => {
      const { [id]: _removed, ...rest } = current;
      return next === undefined ? rest : { ...rest, [id]: next };
    });

  const send = () =>
    runBusy(async () => {
      setTried(true);
      if (needsConsent || blockedByConsent || problems.length > 0) return;
      try {
        const next = await answerForm(form.formId, form.personId, {
          answers: declining ? {} : cleanAnswers(form.questions, answers),
          consent: asks ? agrees : null,
        });
        setForm(next);
        setAnswers(next.answers);
        setSent(true);
      } catch (failure) {
        fail(failure);
      }
    });

  const takeBack = () =>
    runBusy(async () => {
      try {
        const next = await withdrawConsent(form.formId, form.personId);
        setForm(next);
        setAnswers(next.answers);
        setAgrees(null);
        setWithdrawing(false);
        setSent(false);
      } catch (failure) {
        setWithdrawing(false);
        fail(failure);
      }
    });

  const state = PORTAL_STATE[form.state];
  const disabled = !form.canAnswer || busy;

  return (
    <PageContent>
      <Section.Root>
        <Section.Header title={form.name} description={`For ${form.personName}. ${state.label}.`} />
        <form
          noValidate
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-w_100% slatepencil-max-w_640px"
          }
          onSubmit={(event) => {
            event.preventDefault();
            if (form.canAnswer) void send();
          }}
        >
          {sent ? (
            <Callout
              variant="success"
              width="full"
              title="Sent"
              description={
                form.canAnswer
                  ? "You can come back and change it while the form is open."
                  : "Thank you."
              }
            />
          ) : null}
          {form.state === "renew" ? (
            <Callout
              variant="info"
              width="full"
              title="Please agree again"
              description="The words you agreed to have changed. Please read them first."
            />
          ) : null}
          {!form.canAnswer && form.state !== "waiting" && !sent ? (
            <Callout
              variant="info"
              width="full"
              title={form.anonymous ? "Answered" : "Closed"}
              description={
                form.anonymous
                  ? "This cannot be looked up again because the form is anonymous."
                  : "This form is not taking answers now."
              }
            />
          ) : null}
          {form.description ? (
            <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
              {form.description}
            </Text>
          ) : null}
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            <Heading level={3} size="sm">
              Why we ask
            </Heading>
            <Text color="secondary">{form.purpose}</Text>
            <Text color="tertiary">
              {`${say("Answers are kept for")} ${describeRetention(form.retentionDays)}, then erased.${form.anonymous ? say(" This form is anonymous: your answer is not linked to you or to your {person}.") : ""}`}
            </Text>
          </div>

          {asks ? (
            <fieldset
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
              }
            >
              <Heading level={3} size="sm" render={<legend id="consent-heading" />}>
                What you agree to
              </Heading>
              <Text className={"slatepencil-white-space_pre-wrap"}>{form.consentText}</Text>
              {isConsentForm ? (
                <RadioGroup
                  aria-labelledby="consent-heading"
                  value={agrees === null ? "" : agrees ? "yes" : "no"}
                  onValueChange={(next) => setAgrees(next === "yes")}
                  className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                >
                  <Radio value="yes" disabled={disabled}>
                    I agree
                  </Radio>
                  <Radio value="no" disabled={disabled}>
                    I do not agree
                  </Radio>
                </RadioGroup>
              ) : (
                <Checkbox
                  variant="soft"
                  checked={agrees === true}
                  disabled={disabled}
                  onCheckedChange={(next) => setAgrees(next ? true : null)}
                >
                  I agree
                </Checkbox>
              )}
              {tried && (needsConsent || blockedByConsent) ? (
                <Text color="danger" role="alert">
                  {isConsentForm
                    ? "Choose whether you agree."
                    : "You need to agree to send this form."}
                </Text>
              ) : null}
            </fieldset>
          ) : null}

          {declining
            ? null
            : form.questions.map((question, index) => (
                <QuestionField
                  key={question.id}
                  question={question}
                  number={index + 1}
                  value={answers[question.id]}
                  error={errorOf(question.id)}
                  disabled={disabled}
                  onChange={(next) => change(question.id, next)}
                />
              ))}

          {tried && problems.some((one) => one.id === null) ? (
            <Text color="danger" role="alert">
              {problems.find((one) => one.id === null)?.message}
            </Text>
          ) : null}

          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
            {form.canAnswer ? (
              <Button type="submit" variant="solid" color="accent" loading={busy}>
                {form.answeredAt ? "Save changes" : isConsentForm ? "Send my answer" : "Send"}
              </Button>
            ) : null}
            {form.canWithdraw ? (
              <Button
                variant="ghost"
                color="danger"
                disabled={busy}
                onClick={() => setWithdrawing(true)}
              >
                Take my consent back
              </Button>
            ) : null}
            <Button href="/portal/forms" variant="ghost">
              Back to forms
            </Button>
          </div>
        </form>
      </Section.Root>
      <ConfirmDialog
        open={withdrawing}
        title="Take your consent back?"
        body="What you answered under it is erased now. You can agree again later while the form is open."
        confirmLabel="Take it back"
        tone="danger"
        busy={busy}
        onCancel={() => setWithdrawing(false)}
        onConfirm={() => void takeBack()}
      />
    </PageContent>
  );
}
