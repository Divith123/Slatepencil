import { useEffect, useState } from "react";
import {
  CERTIFICATE_FIELDS,
  CERTIFICATE_FIELD_IDS,
  CERTIFICATE_KINDS,
  CERTIFICATE_KIND_IDS,
  fieldsIn,
  startingTemplate,
  unknownFields,
  type CertificateKind,
  type CertificateTemplateDetailDto,
} from "@/lib/domain/certificates";
import { Button, DetailSection, Field, Input, Tag, Text, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { formatDay } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import {
  archiveTemplate,
  createTemplate,
  fetchTemplate,
  updateTemplate,
  type TemplatePayload,
} from "../../../certificates/_lib/certificates-api";
import { kindLabel } from "../../../certificates/_lib/presentation";

const KIND_OPTIONS = CERTIFICATE_KIND_IDS.map((kind) => ({ value: kind, label: kindLabel(kind) }));

const PREFIX_INPUT = /[^A-Z0-9]/g;

/**
 * A template: its kind, name and number prefix, and the wording with its fields. A new one starts
 * from the wording suggested for its kind, in the institution's words; saving changed wording on
 * an existing one adds a version, and the panel lists every version.
 */
export function TemplatePanel({
  id,
  onSaved,
  onClose,
}: {
  /** The template to change; null for a new one. */
  id: string | null;
  onSaved: (template: CertificateTemplateDetailDto) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const say = usePhrase();
  const [loaded, setLoaded] = useState<CertificateTemplateDetailDto | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [kind, setKind] = useState<CertificateKind>("enrolment");
  const [form, setForm] = useState<TemplatePayload>(() => newForm("enrolment"));
  const [wordingTouched, setWordingTouched] = useState(false);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  function newForm(next: CertificateKind): TemplatePayload {
    return {
      name: CERTIFICATE_KINDS[next].label,
      prefix: CERTIFICATE_KINDS[next].prefix,
      ...startingTemplate(next, terms),
      signatoryName: "",
      signatoryTitle: say("{Head}"),
    };
  }

  useEffect(() => {
    if (!id) return;
    const controller = new AbortController();
    fetchTemplate(id, controller.signal)
      .then((template) => {
        setLoaded(template);
        setKind(template.kind);
        setForm({
          name: template.name,
          prefix: template.prefix,
          title: template.current.title,
          body: template.current.body,
          signatoryName: template.current.signatoryName,
          signatoryTitle: template.current.signatoryTitle,
        });
      })
      .catch((failure: unknown) => {
        if (!controller.signal.aborted) {
          setLoadError(
            failure instanceof Error ? failure.message : "This template could not be opened.",
          );
        }
      });
    return () => controller.abort();
  }, [id]);

  if (id && !loaded) {
    return (
      <FormPanel
        title="Certificate template"
        submitLabel="Save"
        busy={false}
        submitDisabled
        onSubmit={() => undefined}
        onClose={onClose}
      >
        <PanelPlaceholder error={loadError} />
      </FormPanel>
    );
  }

  const set = (changes: Partial<TemplatePayload>) =>
    setForm((current) => ({ ...current, ...changes }));
  const unknown = unknownFields(`${form.title}\n${form.body}`);
  const named = fieldsIn(form.body).includes("name");
  const problem =
    unknown.length > 0
      ? `${unknown.map((name) => `{{${name}}}`).join(", ")} ${unknown.length === 1 ? "is not a field" : "are not fields"}. Use one of those listed below.`
      : !named && form.body.trim() !== ""
        ? "The wording must name the person, with {{name}}."
        : null;
  const missing =
    form.name.trim() === "" ||
    form.prefix === "" ||
    form.title.trim() === "" ||
    form.body.trim() === "";

  async function save() {
    if (missing || problem) return;
    await runBusy(async () => {
      setError(null);
      try {
        onSaved(
          loaded ? await updateTemplate(loaded.id, form) : await createTemplate({ ...form, kind }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The template could not be saved.");
      }
    });
  }

  async function toggleArchive() {
    if (!loaded) return;
    await runBusy(async () => {
      setError(null);
      try {
        const next = await archiveTemplate(loaded.id, !loaded.archived);
        setLoaded(next);
        onSaved(next);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The template could not be changed.");
      }
    });
  }

  return (
    <FormPanel
      title={loaded ? loaded.name : "New template"}
      submitLabel={loaded ? "Save" : "Add template"}
      busy={busy}
      submitDisabled={missing || problem !== null}
      error={error}
      secondary={
        loaded ? (
          <Button variant="ghost" disabled={busy} onClick={() => void toggleArchive()}>
            {loaded.archived ? "Bring back into use" : "Archive"}
          </Button>
        ) : undefined
      }
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        {loaded ? (
          <Text color="secondary">{`${kindLabel(kind)}${loaded.archived ? ", archived: nothing new is prepared from it" : ""}`}</Text>
        ) : (
          <Field.Root>
            <Field.Label htmlFor="template-kind">Kind</Field.Label>
            <OptionSelect
              id="template-kind"
              value={kind}
              options={KIND_OPTIONS}
              onChange={(next) => {
                if (!next) return;
                const chosen = next as CertificateKind;
                setKind(chosen);
                if (!wordingTouched) setForm(newForm(chosen));
              }}
            />
            <Field.Description>{say(CERTIFICATE_KINDS[kind].hint)}.</Field.Description>
          </Field.Root>
        )}
        <div className={"slatepencil-d_grid slatepencil-grid-tc_2fr_1fr slatepencil-gap_2"}>
          <Field.Root>
            <Field.Label htmlFor="template-name">Name</Field.Label>
            <Input
              id="template-name"
              value={form.name}
              onValueChange={(name) => set({ name })}
              maxLength={80}
              autoComplete="off"
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="template-prefix">Number prefix</Field.Label>
            <Input
              id="template-prefix"
              value={form.prefix}
              onValueChange={(value) =>
                set({ prefix: value.toUpperCase().replace(PREFIX_INPUT, "").slice(0, 8) })
              }
              maxLength={8}
              autoComplete="off"
            />
          </Field.Root>
        </div>
        <Field.Root>
          <Field.Label htmlFor="template-title">Heading</Field.Label>
          <Input
            id="template-title"
            value={form.title}
            onValueChange={(title) => {
              setWordingTouched(true);
              set({ title });
            }}
            maxLength={120}
            autoComplete="off"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="template-body">Wording</Field.Label>
          <Textarea
            id="template-body"
            value={form.body}
            onValueChange={(body) => {
              setWordingTouched(true);
              set({ body });
            }}
            resize="auto"
            maxRows={20}
            maxLength={6000}
          />
          <Field.Description>
            A blank line starts a new paragraph. Fields in double braces are filled from the record
            when it is issued.
          </Field.Description>
          {problem ? (
            <Text color="danger" role="alert">
              {problem}
            </Text>
          ) : null}
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_2"}>
          <Field.Root>
            <Field.Label htmlFor="template-signatory">Signed by</Field.Label>
            <Input
              id="template-signatory"
              value={form.signatoryName}
              onValueChange={(signatoryName) => set({ signatoryName })}
              maxLength={120}
              autoComplete="off"
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="template-signatory-title">Position</Field.Label>
            <Input
              id="template-signatory-title"
              value={form.signatoryTitle}
              onValueChange={(signatoryTitle) => set({ signatoryTitle })}
              maxLength={120}
              autoComplete="off"
            />
          </Field.Root>
        </div>
      </div>
      <DetailSection title="Fields">
        <dl
          className={
            "slatepencil-m_0 slatepencil-d_grid slatepencil-grid-tc_auto_1fr slatepencil-ai_center slatepencil-cg_3 slatepencil-rg_1.5 slatepencil-px_3 slatepencil-pb_2"
          }
        >
          {CERTIFICATE_FIELD_IDS.map((field) => (
            <div key={field} className={"slatepencil-d_contents"}>
              <dt>
                <Tag color="gray" weight="medium">{`{{${field}}}`}</Tag>
              </dt>
              <dd className={"slatepencil-m_0"}>
                <Text color="secondary">
                  {`${say(CERTIFICATE_FIELDS[field].label)}${CERTIFICATE_FIELDS[field].optional ? ", left out when empty" : ""}`}
                </Text>
              </dd>
            </div>
          ))}
        </dl>
      </DetailSection>
      {loaded ? (
        <DetailSection title="Versions" count={loaded.versions.length}>
          <ol
            className={
              "slatepencil-li-s_none slatepencil-m_0 slatepencil-px_3 slatepencil-pb_2 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
            }
          >
            {loaded.versions.map((version) => (
              <li key={version.id}>
                <Text color={version.version === loaded.current.version ? "primary" : "secondary"}>
                  {`Version ${version.version}${version.version === loaded.current.version ? " (in use)" : ""}, ${version.createdByName}, ${formatDay(version.createdAt.slice(0, 10))}`}
                </Text>
              </li>
            ))}
          </ol>
          {loaded.issuedCount > 0 ? (
            <div className={"slatepencil-px_3 slatepencil-pb_2"}>
              <Text color="tertiary">
                {`${loaded.issuedCount} issued from it. Each keeps the version it was issued with.`}
              </Text>
            </div>
          ) : null}
        </DetailSection>
      ) : null}
    </FormPanel>
  );
}
