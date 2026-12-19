import { useEffect, useState } from "react";

import { AuthField } from "../../../_auth/_components/fields/auth-field";
import { ROOT_DOMAIN, suggestSubdomain, workspaceHost } from "../../_lib/host";
import { checkSubdomain, type SubdomainStatus } from "../../_lib/institution/workspace-api";
import { subdomain as subdomainRule, type ErrorMap } from "../../_lib/institution/validation";
import type { IdentityForm } from "../types";
import { LogoUploader } from "../shared/fields/logo-uploader";
import { RegistrationFields } from "../shared/fields/registration-fields";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import { Entrance } from "../../../_components/layout/entrance";
import { Button, IconPlus, Input, InputGroup, Text } from "@repo/ui";
import { termsFor } from "@/lib/institution";

const CHECK_DELAY_MS = 400;

interface StepIdentityProps {
  identity: IdentityForm;
  /** Where the institution is, which decides what it is asked to register. */
  countryCode: string;
  onChange: (patch: Partial<IdentityForm>) => void;
  logo: string | null;
  onLogoChange: (value: string | null) => void;
  errors: ErrorMap;
  onContinue: () => void;
}

export function StepIdentity({
  identity,
  countryCode,
  onChange,
  logo,
  onLogoChange,
  errors,
  onContinue,
}: StepIdentityProps) {
  // A restored address belongs to the institution, so a later rename must not
  // overwrite it unless the person types over it themselves.
  const [subdomainEdited, setSubdomainEdited] = useState(identity.subdomain.trim().length > 0);
  const [checked, setChecked] = useState<{ value: string; result: SubdomainStatus } | null>(null);
  // Affiliation is optional, so it stays folded away unless it already holds something.
  const [affiliationOpened, setAffiliationOpened] = useState(false);
  const showAffiliation =
    affiliationOpened ||
    Boolean(
      identity.establishmentYear ||
      identity.affiliationBoard ||
      identity.affiliationNumber ||
      identity.registrationNumber ||
      identity.registration.governmentId ||
      identity.registration.levels.length > 0 ||
      errors.governmentId ||
      errors.establishmentYear ||
      errors.affiliationBoard ||
      errors.affiliationNumber ||
      errors.registrationNumber,
    );

  const value = identity.subdomain.trim();
  const domainError = ROOT_DOMAIN ? null : "This deployment has no workspace domain set.";
  const formatError = value.length === 0 ? (errors.subdomain ?? null) : subdomainRule(value);
  const status: SubdomainStatus | "checking" | "idle" =
    !ROOT_DOMAIN || value.length === 0 || formatError
      ? "idle"
      : checked && checked.value === value
        ? checked.result
        : "checking";

  useEffect(() => {
    if (!ROOT_DOMAIN || value.length === 0 || formatError) return;
    const handle = setTimeout(() => {
      void checkSubdomain(value).then((result) => setChecked({ value, result }));
    }, CHECK_DELAY_MS);
    return () => clearTimeout(handle);
  }, [value, formatError]);

  const host = workspaceHost(value);
  const taken = status === "taken" ? `${host} is already taken.` : null;
  const fieldError = domainError ?? taken ?? formatError;
  const shown: ErrorMap = fieldError ? { ...errors, subdomain: fieldError } : errors;

  const statusLine = (() => {
    if (status === "checking") return { text: "Checking that address", tone: "secondary" as const };
    if (status === "available") return { text: `${host} is free`, tone: "success" as const };
    if (status === "unknown")
      return { text: "Couldn't check that address", tone: "warning" as const };
    return null;
  })();

  function patchName(name: string) {
    const patch: Partial<IdentityForm> = { name };
    if (!subdomainEdited) patch.subdomain = suggestSubdomain(name, identity.code);
    onChange(patch);
  }

  function patchCode(code: string) {
    const patch: Partial<IdentityForm> = { code };
    if (!subdomainEdited) patch.subdomain = suggestSubdomain(identity.name, code);
    onChange(patch);
  }

  return (
    <StepLayout
      title="Name your institution"
      subtitle="This is how it appears across Slatepencil."
      footer={<StepActions onContinue={onContinue} errors={shown} />}
    >
      <section>
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4"
          }
        >
          <div className={"slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_4"}>
            <div className={"slatepencil-w_96px slatepencil-flex-sh_0"}>
              <LogoUploader
                id="institution-logo"
                label="Logo"
                value={logo}
                onChange={onLogoChange}
              />
            </div>
            <div
              className={
                "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_4"
              }
            >
              <AuthField
                id="institution-name"
                label="Institution name"
                error={errors.name}
                required
              >
                <Input
                  id="institution-name"
                  value={identity.name}
                  onValueChange={patchName}
                  placeholder={`e.g. Greenwood ${termsFor({ type: identity.type, kind: identity.kind, countryCode }).institution.one}`}
                  aria-invalid={errors.name ? true : undefined}
                  aria-describedby={errors.name ? "institution-name-error" : undefined}
                  aria-required={true}
                />
              </AuthField>
              <AuthField
                id="institution-code"
                label="Institution code"
                error={errors.code}
                required
              >
                <Input
                  id="institution-code"
                  value={identity.code}
                  onValueChange={patchCode}
                  placeholder="e.g. ACME-001"
                  aria-invalid={errors.code ? true : undefined}
                  aria-describedby={errors.code ? "institution-code-error" : undefined}
                  aria-required={true}
                />
              </AuthField>
            </div>
          </div>

          <AuthField id="subdomain" label="Workspace address" error={shown.subdomain} required>
            <InputGroup
              startElement={<span>https://</span>}
              endElement={ROOT_DOMAIN ? <span>.{ROOT_DOMAIN}</span> : undefined}
            >
              <Input
                id="subdomain"
                value={identity.subdomain}
                onValueChange={(next) => {
                  setSubdomainEdited(true);
                  onChange({
                    subdomain: next
                      .toLowerCase()
                      .replace(/\s+/g, "-")
                      .replace(/[^a-z0-9-]/g, ""),
                  });
                }}
                placeholder="greenfield"
                autoComplete="off"
                spellCheck={false}
                aria-invalid={shown.subdomain ? true : undefined}
                aria-describedby={shown.subdomain ? "subdomain-error" : undefined}
                aria-required={true}
              />
            </InputGroup>
            {statusLine !== null ? (
              <Text
                size="sm"
                color={statusLine.tone}
                render={<span />}
                aria-live="polite"
                className={"slatepencil-mt_1.5"}
              >
                {statusLine.text}
              </Text>
            ) : null}
          </AuthField>
        </div>
      </section>

      {showAffiliation ? (
        <Entrance trigger="affiliation">
          <RegistrationFields
            identity={identity}
            countryCode={countryCode}
            errors={errors}
            onChange={onChange}
          />
        </Entrance>
      ) : (
        <Button
          type="button"
          variant="ghost"
          className={"slatepencil-ms_-2 slatepencil-as_flex-start"}
          startIcon={<IconPlus size={14} />}
          onClick={() => setAffiliationOpened(true)}
        >
          Add registration details
        </Button>
      )}
    </StepLayout>
  );
}
