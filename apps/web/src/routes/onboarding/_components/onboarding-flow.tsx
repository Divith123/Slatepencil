import { useEffect, useMemo, useRef, useState } from "react";
import { useRouter } from "@/lib/nav";
import { rememberActiveWorkspace } from "@/lib/workspace/switch";
import { rememberOnboardingCelebration } from "@/lib/ui/onboarding-celebration";
import { StepDirectionContext, type StepDirection } from "./shared/step/step-direction";
import { StepPage } from "./step-page";
import { StepBranding } from "./steps/step-branding";
import { StepConfiguration } from "./steps/step-configuration";
import { StepIdentity } from "./steps/step-identity";
import { StepLocation } from "./steps/step-location";
import { StepPeople } from "./steps/step-people";
import { StepTrial } from "./steps/step-trial";
import { StepType } from "./steps/step-type";
import { StepWelcome } from "./steps/step-welcome";
import type { OnboardingStep } from "./types";
import { readSaved } from "../_lib/draft";
import { createInstitutionForm, validateStep } from "../_lib/institution/institution-form";
import { FIRST_STEP, isForward, previousStep, STEP_SEQUENCE } from "../_lib/steps";
import { countryTimezones, findCountry } from "../_lib/location/geo";
import { usualHours } from "@/lib/time/day-plan";
import { defaultWorkingWeek } from "../_lib/institution/options";
import { fetchWorkspace, restoreForm, saveWorkspace } from "../_lib/institution/workspace-api";
import { focusFirstInvalid, type ErrorMap } from "../_lib/institution/validation";
import { useBusy } from "@/lib/ui/busy";

/**
 * The wizard survives a refresh: the current step and every answer live in
 * sessionStorage for this tab only, and are dropped once the flow completes.
 */
const STORAGE_KEY = "slatepencil-onboarding";
/** Adding an institution to an account that has one keeps its draft apart from a first setup. */
const ADD_STORAGE_KEY = "slatepencil-onboarding-add";
const LAST_STEP = 9;

function clampStep(value: number): OnboardingStep {
  const rounded = Math.round(value);
  // A draft saved before the welcome screen was removed may still say step 1.
  return (STEP_SEQUENCE as readonly number[]).includes(rounded)
    ? (rounded as OnboardingStep)
    : FIRST_STEP;
}

/**
 * The wizard that sets an institution up. `first` is the account's first, which closes for good
 * once saved; `add` is one more for an account that already has some, and can be left at the
 * start to go back to the one it was working in.
 */
export function OnboardingFlow({
  mode = "first",
  userId,
}: {
  mode?: "first" | "add";
  userId: string;
}) {
  const router = useRouter();
  const storageKey = mode === "add" ? ADD_STORAGE_KEY : STORAGE_KEY;

  const [step, setStep] = useState<OnboardingStep>(FIRST_STEP);
  const [direction, setDirection] = useState<StepDirection>("forward");
  const [form, setForm] = useState(createInstitutionForm);
  const [showErrorsFor, setShowErrorsFor] = useState<Set<number>>(() => new Set());
  const [restored, setRestored] = useState(false);
  const [saving, runBusy] = useBusy();
  const [saveError, setSaveError] = useState<string | null>(null);
  // Read before the save effect ever writes the key, so the server restore
  // below can tell real local edits apart from this tab's own first write.
  const hadLocalEdits = useRef(false);
  // Until the person picks the working days or hours themselves, they follow the country and the
  // kind of place. (Kept under its first name so a draft saved before hours were suggested resumes.)
  const weekChosen = useRef(false);
  const stepRef = useRef<OnboardingStep>(FIRST_STEP);

  // Restoring after mount is what keeps the server frame and the first client frame
  // identical; reading it while rendering would hydrate a different step.
  useEffect(() => {
    const saved = readSaved(storageKey);
    hadLocalEdits.current = saved !== null;
    weekChosen.current = saved?.weekChosen === true;
    if (saved) {
      setStep(clampStep(saved.step));
      setForm((previous) => ({
        ...previous,
        identity: { ...previous.identity, ...saved.form.identity },
        location: { ...previous.location, ...saved.form.location },
        people: { ...previous.people, ...saved.form.people },
        configuration: { ...previous.configuration, ...saved.form.configuration },
        branding: { ...previous.branding, ...saved.form.branding },
        plan: { ...previous.plan, ...saved.form.plan },
      }));
    }
    setRestored(true);
  }, [storageKey]);

  useEffect(() => {
    if (!restored) return;
    stepRef.current = step;
    try {
      if (step === LAST_STEP) {
        window.sessionStorage.removeItem(storageKey);
      } else {
        window.sessionStorage.setItem(
          storageKey,
          JSON.stringify({ step, form, weekChosen: weekChosen.current }),
        );
      }
    } catch {
      // Storage can be blocked; the wizard still works, it just will not resume.
    }
  }, [step, form, restored, storageKey]);

  const validation = useMemo(
    () => ({
      2: validateStep(2, form),
      3: validateStep(3, form),
      4: validateStep(4, form),
      5: validateStep(5, form),
      6: validateStep(6, form),
      7: validateStep(7, form),
    }),
    [form],
  );

  type InputStep = 2 | 3 | 4 | 5 | 6 | 7;

  // Once the workspace is saved there is nothing left to go back to.
  const canGoBack = step !== LAST_STEP && previousStep(step) !== null;

  function goTo(next: OnboardingStep) {
    setDirection(isForward(step, next) ? "forward" : "backward");
    setStep(next);
    if (next === 6 && !weekChosen.current) {
      setForm((previous) => ({
        ...previous,
        configuration: {
          ...previous.configuration,
          workingWeek: defaultWorkingWeek(
            previous.location.countryCode,
            previous.identity.type,
            previous.identity.kind,
          ),
          ...usualHours(
            previous.identity.type,
            previous.identity.kind,
            previous.location.countryCode,
          ),
        },
      }));
    }
  }

  const errorsFor = (current: number): ErrorMap => validation[current as InputStep]?.errors ?? {};

  const warningsFor = (current: number): ErrorMap =>
    validation[current as InputStep]?.warnings ?? {};

  const visibleErrors = (current: number): ErrorMap =>
    showErrorsFor.has(current) ? errorsFor(current) : {};

  function attemptNext(from: OnboardingStep, to: OnboardingStep) {
    const errors = errorsFor(from);
    if (Object.keys(errors).length > 0) {
      setShowErrorsFor((previous) => new Set(previous).add(from));
      focusFirstInvalid(errors);
      return;
    }
    setShowErrorsFor((previous) => {
      const next = new Set(previous);
      next.delete(from);
      return next;
    });
    goTo(to);
  }

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key !== "Escape") return;
      // Escape inside the crop dialog belongs to that dialog, not the wizard.
      if (document.querySelector("[data-crop-frame]")) return;
      const target = event.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      const previous = previousStep(step);
      if (previous !== null && step !== LAST_STEP) {
        setDirection("backward");
        setStep(previous as OnboardingStep);
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [step]);

  // A returning device resumes from the server, but only when this tab has
  // no unsaved local edits, which always win over what was last persisted.
  // The check reads the ref, not the key: the save effect above writes the
  // key on its first run, which would make every fresh tab look edited.
  useEffect(() => {
    if (mode === "add" || !restored || hadLocalEdits.current) return;

    let alive = true;
    fetchWorkspace().then((saved) => {
      // Once answers start landing, the draft must not replace them mid-flow.
      if (alive && saved && stepRef.current === FIRST_STEP) {
        // A saved institution has had its days chosen; they are not to be replaced by a suggestion.
        weekChosen.current = true;
        setForm(restoreForm(saved));
      }
    });
    return () => {
      alive = false;
    };
  }, [restored, mode]);

  /** Persist before the Plan step's confirmation, so nothing is lost on finish. */
  async function persist(): Promise<boolean> {
    setSaveError(null);
    let saved = false;
    await runBusy(async () => {
      const outcome = await saveWorkspace(form);
      if (outcome.status === "ok") {
        const id = outcome.workspace.id;
        if (typeof id === "string") {
          rememberActiveWorkspace(id);
          rememberOnboardingCelebration(userId, id, mode);
        }
        saved = true;
        return;
      }
      if (outcome.status === "unauthorized") {
        router.replace("/login");
        return;
      }
      setSaveError(outcome.message);
    });
    return saved;
  }

  async function finishTrial() {
    if (await persist()) goTo(9);
  }

  return (
    <StepDirectionContext value={direction}>
      <StepPage
        onBack={
          canGoBack
            ? () => goTo(previousStep(step) as OnboardingStep)
            : mode === "add" && step !== LAST_STEP
              ? () => router.push("/dashboard")
              : undefined
        }
      >
        {step === 2 && (
          <StepType
            identity={form.identity}
            onChange={(patch) =>
              setForm((previous) => ({
                ...previous,
                identity: { ...previous.identity, ...patch },
              }))
            }
            errors={visibleErrors(2)}
            onContinue={() => attemptNext(2, 3)}
          />
        )}

        {step === 3 && (
          <StepIdentity
            identity={form.identity}
            countryCode={form.location.countryCode}
            onChange={(patch) =>
              setForm((previous) => ({
                ...previous,
                identity: { ...previous.identity, ...patch },
              }))
            }
            logo={form.branding.institutionLogo}
            onLogoChange={(value) =>
              setForm((previous) => ({
                ...previous,
                branding: { ...previous.branding, institutionLogo: value },
              }))
            }
            errors={visibleErrors(3)}
            onContinue={() => attemptNext(3, 5)}
          />
        )}

        {step === 4 && (
          <StepLocation
            location={form.location}
            onChange={(patch) =>
              setForm((previous) => ({ ...previous, location: { ...previous.location, ...patch } }))
            }
            onCountryChange={async (code) => {
              const [country, zones] = await Promise.all([
                findCountry(code),
                countryTimezones(code),
              ]);
              setForm((previous) => ({
                ...previous,
                configuration: {
                  ...previous.configuration,
                  currency: country?.currency ?? "",
                  timezone:
                    zones.length > 0 && !zones.includes(previous.configuration.timezone)
                      ? (zones[0] ?? previous.configuration.timezone)
                      : previous.configuration.timezone,
                },
              }));
            }}
            errors={visibleErrors(4)}
            onContinue={() => attemptNext(4, 2)}
          />
        )}

        {step === 5 && (
          <StepPeople
            countryCode={form.location.countryCode}
            identity={form.identity}
            people={form.people}
            onChange={(patch) =>
              setForm((previous) => ({
                ...previous,
                people: { ...previous.people, ...patch },
              }))
            }
            errors={visibleErrors(5)}
            onContinue={() => attemptNext(5, 6)}
          />
        )}

        {step === 6 && (
          <StepConfiguration
            countryCode={form.location.countryCode}
            configuration={form.configuration}
            onChange={(patch) => {
              if (
                patch.workingWeek !== undefined ||
                patch.startTime !== undefined ||
                patch.endTime !== undefined
              ) {
                weekChosen.current = true;
              }
              setForm((previous) => ({
                ...previous,
                configuration: { ...previous.configuration, ...patch },
              }));
            }}
            errors={visibleErrors(6)}
            onContinue={() => attemptNext(6, 7)}
          />
        )}

        {step === 7 && (
          <StepBranding
            branding={form.branding}
            onChange={(patch) =>
              setForm((previous) => ({
                ...previous,
                branding: { ...previous.branding, ...patch },
              }))
            }
            institutionName={form.identity.name}
            errors={visibleErrors(7)}
            warnings={warningsFor(7)}
            onContinue={() => attemptNext(7, 8)}
          />
        )}

        {step === 8 && (
          <StepTrial
            plan={form.plan}
            onPlanChange={(patch) =>
              setForm((previous) => ({ ...previous, plan: { ...previous.plan, ...patch } }))
            }
            currency={form.configuration.currency}
            saving={saving}
            saveError={saveError}
            onContinue={() => void finishTrial()}
          />
        )}

        {step === 9 && <StepWelcome form={form} onDone={() => router.push("/setup")} />}
      </StepPage>
    </StepDirectionContext>
  );
}
