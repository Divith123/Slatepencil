import { CheckboxGroup, Input } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import {
  CREDIT_SYSTEMS,
  TERM_SYSTEMS,
  affiliationWords,
  defaultCreditSystem,
  defaultTermSystem,
  governmentIdRule,
  levelsFor,
  usesCredits,
  type Registration,
} from "@/lib/institution";
import { AuthField } from "../../../../_auth/_components/fields/auth-field";
import type { ErrorMap } from "../../../_lib/institution/validation";
import type { IdentityForm } from "../../types";

/**
 * The questions about what an institution is registered as, asked in the words of its type and
 * country: a school in India is asked for its UDISE+ code and board, a university in England for
 * its UKPRN and regulator. What is not asked of this type is left out, not greyed.
 */
export function RegistrationFields({
  identity,
  countryCode,
  errors,
  onChange,
}: {
  identity: IdentityForm;
  countryCode: string;
  errors: ErrorMap;
  onChange: (patch: Partial<IdentityForm>) => void;
}) {
  const { type, registration } = identity;
  const words = affiliationWords(type);
  const idRule = governmentIdRule(type, countryCode);
  const levels = type ? levelsFor(type) : [];
  const termDefault = defaultTermSystem(type, countryCode);
  const creditDefault = defaultCreditSystem(type, countryCode);
  const setRegistration = (patch: Partial<Registration>) =>
    onChange({ registration: { ...registration, ...patch } });

  return (
    <div
      className={
        "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4"
      }
    >
      <AuthField
        id="establishment-year"
        label="Establishment year"
        error={errors.establishmentYear}
      >
        <Input
          id="establishment-year"
          inputMode="numeric"
          maxLength={4}
          value={identity.establishmentYear}
          onValueChange={(next) => onChange({ establishmentYear: next.replace(/\D/g, "") })}
          placeholder="e.g. 1998"
          aria-invalid={errors.establishmentYear ? true : undefined}
          aria-describedby={errors.establishmentYear ? "establishment-year-error" : undefined}
        />
      </AuthField>

      {idRule ? (
        <AuthField id="government-id" label={idRule.label} error={errors.governmentId}>
          <Input
            id="government-id"
            value={registration.governmentId}
            onValueChange={(governmentId) => setRegistration({ governmentId })}
            placeholder={idRule.placeholder}
            autoComplete="off"
            aria-invalid={errors.governmentId ? true : undefined}
            aria-describedby={errors.governmentId ? "government-id-error" : undefined}
          />
        </AuthField>
      ) : null}

      <AuthField id="affiliation-board" label={words.board.label} error={errors.affiliationBoard}>
        <Input
          id="affiliation-board"
          value={identity.affiliationBoard}
          onValueChange={(affiliationBoard) => onChange({ affiliationBoard })}
          placeholder={words.board.placeholder}
          aria-invalid={errors.affiliationBoard ? true : undefined}
          aria-describedby={errors.affiliationBoard ? "affiliation-board-error" : undefined}
        />
      </AuthField>

      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
        }
      >
        <AuthField
          id="affiliation-number"
          label={words.number.label}
          error={errors.affiliationNumber}
        >
          <Input
            id="affiliation-number"
            value={identity.affiliationNumber}
            onValueChange={(affiliationNumber) => onChange({ affiliationNumber })}
            placeholder={words.number.placeholder}
            aria-invalid={errors.affiliationNumber ? true : undefined}
            aria-describedby={errors.affiliationNumber ? "affiliation-number-error" : undefined}
          />
        </AuthField>

        <AuthField
          id="registration-number"
          label="Society or trust registration number"
          error={errors.registrationNumber}
        >
          <Input
            id="registration-number"
            value={identity.registrationNumber}
            onValueChange={(registrationNumber) => onChange({ registrationNumber })}
            placeholder="e.g. REG/2019/0042"
            aria-invalid={errors.registrationNumber ? true : undefined}
            aria-describedby={errors.registrationNumber ? "registration-number-error" : undefined}
          />
        </AuthField>
      </div>

      {levels.length > 0 ? (
        <AuthField id="levels" label="Levels you teach">
          <CheckboxGroup
            aria-label="Levels you teach"
            options={levels.map((level) => ({ label: level.label, value: level.id }))}
            value={registration.levels}
            onValueChange={(next) => setRegistration({ levels: next })}
          />
        </AuthField>
      ) : null}

      {type && usesCredits(type) ? (
        <AuthField id="credit-system" label="How courses are weighed">
          <OptionSelect
            id="credit-system"
            size="md"
            value={registration.creditSystem || creditDefault}
            options={CREDIT_SYSTEMS.map((item) => ({ value: item.id, label: item.label }))}
            onChange={(next) => setRegistration({ creditSystem: next ?? creditDefault })}
          />
        </AuthField>
      ) : null}

      <AuthField id="term-system" label="How the year is divided">
        <OptionSelect
          id="term-system"
          size="md"
          value={registration.termSystem || termDefault}
          options={TERM_SYSTEMS.map((item) => ({ value: item.id, label: item.label }))}
          onChange={(next) => setRegistration({ termSystem: next ?? termDefault })}
        />
      </AuthField>
    </div>
  );
}
