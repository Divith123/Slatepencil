import { forgetWorkspace } from "@/lib/workspace/current";
import { API_URL } from "@/lib/api/client";
import { effectiveRegistration, readRegistration } from "@/lib/institution";
import { createInstitutionForm } from "./institution-form";
import type { ConfigurationForm, InstitutionForm, WeekDayId } from "../../_components/types";

interface WorkspaceResponse {
  workspace: Record<string, unknown> | null;
}

function pick(value: unknown, fallback: string): string {
  return typeof value === "string" ? value : fallback;
}

async function call(path: string, init?: RequestInit): Promise<Response> {
  return fetch(`${API_URL}${path}`, {
    credentials: "include",
    cache: "no-store",
    ...init,
  });
}

/** Load the saved workspace so a returning user resumes where they left off. */
export async function fetchWorkspace(): Promise<Record<string, unknown> | null> {
  const response = await call("/v1/onboarding");
  if (!response.ok) return null;
  const payload = (await response.json().catch(() => null)) as WorkspaceResponse | null;
  return payload?.workspace ?? null;
}

/** Map a saved workspace row back into the wizard's form shape. */
export function restoreForm(saved: Record<string, unknown>): InstitutionForm {
  const form = createInstitutionForm();
  const branding = (saved.branding ?? {}) as Record<string, unknown>;
  const row = saved as Record<string, string | null | string[] | boolean | undefined>;

  return {
    identity: {
      ...form.identity,
      name: pick(row.name, ""),
      code: pick(row.code, ""),
      type: (pick(row.type, "") || null) as InstitutionForm["identity"]["type"],
      kind: pick(row.institutionKind, ""),
      otherType: pick(row.otherType, ""),
      affiliationBoard: pick(row.affiliationBoard, ""),
      affiliationNumber: pick(row.affiliationNumber, ""),
      registrationNumber: pick(row.registrationNumber, ""),
      establishmentYear: pick(row.establishmentYear, ""),
      registration: readRegistration(saved.registration),
      subdomain: pick(row.subdomain, ""),
    },
    location: {
      ...form.location,
      countryCode: pick(row.countryCode, ""),
      country: pick(row.country, ""),
      stateCode: pick(row.stateCode, ""),
      state: pick(row.state, ""),
      cityId: pick(row.cityId, ""),
      city: pick(row.city, ""),
      pinCode: pick(row.pinCode, ""),
      postalExists: typeof row.postalExists === "boolean" ? row.postalExists : null,
      address: pick(row.address, ""),
    },
    people: {
      ...form.people,
      principalName: pick(row.principalName, ""),
      correspondentName: pick(row.correspondentName, ""),
      adminContact: pick(row.adminContact, ""),
      financeContact: pick(row.financeContact, ""),
      phone: pick(row.phone, ""),
      email: pick(row.contactEmail, ""),
      website: pick(row.website, ""),
    },
    configuration: {
      ...form.configuration,
      language: pick(row.language, "en"),
      timezone: pick(row.timezone, form.configuration.timezone),
      dateFormat: pick(row.dateFormat, "DD/MM/YYYY"),
      currency: pick(row.currency, ""),
      workingWeek: Array.isArray(row.workingWeek)
        ? (row.workingWeek.filter((day) => typeof day === "string") as WeekDayId[])
        : form.configuration.workingWeek,
      saturdayOff: (row.saturdayOff as ConfigurationForm["saturdayOff"]) ?? "none",
      startTime: pick(row.startTime, "08:30"),
      endTime: pick(row.endTime, "16:00"),
      absenceAlerts: row.absenceAlerts === true,
    },
    branding: {
      ...form.branding,
      institutionLogo:
        typeof branding.institutionLogo === "string" ? branding.institutionLogo : null,
      loginLogo: typeof branding.loginLogo === "string" ? branding.loginLogo : null,
      primaryColor: pick(branding.primaryColor, ""),
      reportCardLogo: typeof branding.reportCardLogo === "string" ? branding.reportCardLogo : null,
      certificateHeader:
        typeof branding.certificateHeader === "string" ? branding.certificateHeader : null,
    },
    plan: {
      planId: row.planId === "pro" || row.planId === "max" ? row.planId : "free",
      billingCycle: row.billingCycle === "annual" ? "annual" : "monthly",
      promoCode: pick(row.promoCode, ""),
    },
  };
}

export type SubdomainStatus = "available" | "taken" | "unknown";

/**
 * Asks the API whether an address is still free. `unknown` means the answer is
 * unavailable, which blocks nothing: the save call still validates it.
 */
export async function checkSubdomain(value: string): Promise<SubdomainStatus> {
  try {
    // The wizard always sets an institution up from nothing, so an address in use is taken, even
    // by the person's own other institutions.
    const response = await call(
      `/v1/onboarding/subdomain?value=${encodeURIComponent(value)}&new=1`,
    );
    if (!response.ok) return "unknown";
    const payload = (await response.json()) as { available?: unknown } | null;
    if (payload?.available === true) return "available";
    if (payload?.available === false) return "taken";
    return "unknown";
  } catch {
    return "unknown";
  }
}

export type SaveOutcome =
  | { status: "ok"; workspace: Record<string, unknown> }
  | { status: "unauthorized" }
  | { status: "failed"; message: string };

/** The answers as the server takes them: only what applies to this type and country is sent. */
function payloadOf(form: InstitutionForm) {
  return {
    identity: {
      ...form.identity,
      // With the usual way of dividing the year filled in where nothing was chosen.
      registration: effectiveRegistration(
        form.identity.registration,
        form.identity.type,
        form.location.countryCode,
      ),
    },
    location: form.location,
    people: form.people,
    configuration: form.configuration,
    branding: form.branding,
    plan: form.plan,
  };
}

async function submit(
  method: "POST" | "PUT",
  path: string,
  form: InstitutionForm,
): Promise<SaveOutcome> {
  try {
    const response = await call(path, {
      method,
      headers: { "content-type": "application/json" },
      body: JSON.stringify(payloadOf(form)),
    });

    if (response.status === 401) return { status: "unauthorized" };
    if (!response.ok) {
      const body = (await response.json().catch(() => null)) as { message?: string } | null;
      return {
        status: "failed",
        message: body?.message ?? "We couldn't save your workspace. Try again.",
      };
    }

    const saved = (await response.json().catch(() => null)) as WorkspaceResponse | null;
    if (!saved?.workspace) {
      return { status: "failed", message: "We couldn't save your workspace. Try again." };
    }
    forgetWorkspace();
    return { status: "ok", workspace: saved.workspace };
  } catch {
    return { status: "failed", message: "We couldn't reach Slatepencil. Check your connection." };
  }
}

/** Sets the institution up under the signed-in account, and makes it the one they work in. */
export const saveWorkspace = (form: InstitutionForm): Promise<SaveOutcome> =>
  submit("POST", "/v1/workspaces", form);

/** Saves changes to the institution being worked in. Only its owner may. */
export const updateWorkspace = (form: InstitutionForm): Promise<SaveOutcome> =>
  submit("PUT", "/v1/onboarding", form);
