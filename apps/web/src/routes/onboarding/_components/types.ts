import type { LocationForm } from "../_lib/location/location-form";

export type { LocationForm };

export type OnboardingStep = 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;

export type { InstitutionType } from "@/lib/institution";
import type { InstitutionType } from "@/lib/institution";
import type { Registration } from "@/lib/institution";

export type WeekDayId = "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";

export interface IdentityForm {
  name: string;
  code: string;
  type: InstitutionType | null;
  /** What the institution is under its type; empty until the person looks at the question. */
  kind: string;
  otherType: string;
  affiliationBoard: string;
  affiliationNumber: string;
  registrationNumber: string;
  establishmentYear: string;
  /** The government's number, the levels taught, credits and terms; what applies depends on type and country. */
  registration: Registration;
  /** Workspace label under the root domain. Collected in its own step. */
  subdomain: string;
}

export type PeopleForm = {
  principalName: string;
  correspondentName: string;
  adminContact: string;
  financeContact: string;
  phone: string;
  email: string;
  website: string;
};

/** Presets covering the usual school calendars without a second control. */
export type SaturdayRule = "none" | "second" | "first-third" | "second-fourth";

export type ConfigurationForm = {
  language: string;
  timezone: string;
  dateFormat: string;
  currency: string;
  workingWeek: WeekDayId[];
  /** Which Saturdays are holidays once Saturday itself works. */
  saturdayOff: SaturdayRule;
  startTime: string;
  endTime: string;
  /** Whether the adults responsible are emailed the day a child is marked absent. */
  absenceAlerts: boolean;
};

export interface BrandingForm {
  institutionLogo: string | null;
  loginLogo: string | null;
  primaryColor: string;
  reportCardLogo: string | null;
  certificateHeader: string | null;
}

export type PlanId = "free" | "pro" | "max";
export type BillingCycle = "monthly" | "annual";

export interface PlanForm {
  planId: PlanId;
  billingCycle: BillingCycle;
  /** Optional promo code entered on the plan step. */
  promoCode: string;
}

export interface InstitutionForm {
  identity: IdentityForm;
  location: LocationForm;
  people: PeopleForm;
  configuration: ConfigurationForm;
  branding: BrandingForm;
  plan: PlanForm;
}
