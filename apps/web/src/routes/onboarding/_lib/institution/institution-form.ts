import type {
  BrandingForm,
  ConfigurationForm,
  IdentityForm,
  InstitutionForm,
  LocationForm,
  PeopleForm,
} from "../../_components/types";
import { EMPTY_REGISTRATION, validateRegistration } from "@/lib/institution";
import { detectTimezone } from "../location/timezones";
import { DEFAULT_WORKING_WEEK } from "./options";
import {
  CODE_RE,
  PLACE_RE,
  REFERENCE_RE,
  contrastOnWhite,
  email,
  emailOrPhone,
  hexColor,
  laterThan,
  normalizeHex,
  personName,
  phone,
  subdomain as subdomainRule,
  text,
  time,
  website,
  year,
  type ErrorMap,
} from "./validation";

export interface StepValidation {
  errors: ErrorMap;
  warnings: ErrorMap;
}

const OTHER_TYPE_MAX = 60;

const ok = (): StepValidation => ({ errors: {}, warnings: {} });

function place(value: string, label: string, required: boolean): string | null {
  return text(value, {
    label,
    required,
    max: 120,
    re: PLACE_RE,
    reMessage: "Use letters, numbers, spaces and basic punctuation only.",
  });
}

function code(value: string): string | null {
  return text(value, {
    label: "your institution code",
    max: 20,
    re: CODE_RE,
    reMessage: "Use 2-20 letters, numbers or hyphens, starting with a letter or number.",
  });
}

function reference(value: string, label: string): string | null {
  if (value.trim().length === 0) return null;
  return text(value, {
    label,
    required: false,
    max: 40,
    re: REFERENCE_RE,
    reMessage: "Use letters, numbers, spaces, dots, slashes or hyphens.",
  });
}

export function createInstitutionForm(): InstitutionForm {
  const timezone = detectTimezone();
  return {
    identity: {
      name: "",
      code: "",
      type: null,
      kind: "",
      otherType: "",
      affiliationBoard: "",
      affiliationNumber: "",
      registrationNumber: "",
      establishmentYear: "",
      registration: { ...EMPTY_REGISTRATION, levels: [] },
      subdomain: "",
    },
    location: {
      countryCode: "",
      country: "",
      stateCode: "",
      state: "",
      cityId: "",
      city: "",
      pinCode: "",
      postalExists: null,
      address: "",
    },
    people: {
      principalName: "",
      correspondentName: "",
      adminContact: "",
      financeContact: "",
      phone: "",
      email: "",
      website: "",
    },
    configuration: {
      language: "en",
      timezone,
      dateFormat: "DD/MM/YYYY",
      currency: "",
      workingWeek: [...DEFAULT_WORKING_WEEK],
      saturdayOff: "none",
      startTime: "08:30",
      endTime: "16:00",
      absenceAlerts: false,
    },
    branding: {
      institutionLogo: null,
      loginLogo: null,
      primaryColor: "",
      reportCardLogo: null,
      certificateHeader: null,
    },
    plan: {
      planId: "free",
      billingCycle: "monthly",
      promoCode: "",
    },
  };
}

function validateIdentity(identity: IdentityForm, countryCode: string): StepValidation {
  const errors: ErrorMap = {};

  const name = text(identity.name, {
    label: "your institution name",
    min: 2,
    max: 120,
    re: /^[\p{L}\p{N}][\p{L}\p{N} .,'’&()-]*$/u,
    reMessage: "Use letters, numbers, spaces and basic punctuation only.",
  });
  if (name) errors.name = name;

  const codeError = code(identity.code);
  if (codeError) errors.code = codeError;

  const board = text(identity.affiliationBoard, {
    label: "the board or university name",
    required: false,
    max: 120,
  });
  if (board) errors.affiliationBoard = board;

  const affiliationNumber = reference(identity.affiliationNumber, "your affiliation number");
  if (affiliationNumber) errors.affiliationNumber = affiliationNumber;

  const registrationNumber = reference(identity.registrationNumber, "your registration number");
  if (registrationNumber) errors.registrationNumber = registrationNumber;

  if (identity.establishmentYear.trim().length > 0) {
    const established = year(identity.establishmentYear, "your establishment year");
    if (established) errors.establishmentYear = established;
  }

  Object.assign(errors, validateRegistration(identity.registration, identity.type, countryCode));

  return { errors, warnings: {} };
}

function validateType(identity: IdentityForm): StepValidation {
  const errors: ErrorMap = {};

  if (identity.type === null) {
    errors.type = "Choose your institution type.";
  } else if (identity.type === "other") {
    const other = text(identity.otherType, {
      label: "your institution type",
      min: 2,
      max: OTHER_TYPE_MAX,
    });
    if (other) errors.otherType = other;
  }

  return { errors, warnings: {} };
}

function validateAddress(identity: IdentityForm): StepValidation {
  const errors: ErrorMap = {};
  const slug = subdomainRule(identity.subdomain);
  if (slug) errors.subdomain = slug;
  return { errors, warnings: {} };
}

function validateLocation(location: LocationForm): StepValidation {
  const errors: ErrorMap = {};

  if (location.countryCode === "") errors.country = "Select a country.";

  // Only speak when the dataset actually knows the country.
  if (location.postalExists === false) {
    errors.pinCode = `That postal code does not exist in ${location.country}.`;
  }

  const address = place(location.address, "your address", false);
  if (address) errors.address = address;

  const state = place(location.state, "your state or province", false);
  if (state) errors.state = state;

  const city = place(location.city, "your city", false);
  if (city) errors.city = city;

  return { errors, warnings: {} };
}

function validatePeople(people: PeopleForm): StepValidation {
  const errors: ErrorMap = {};

  const principal = personName(people.principalName, "the head's name", {
    optional: true,
  });
  if (principal) errors.principalName = principal;

  const correspondent = personName(people.correspondentName, "the correspondent or director name", {
    optional: true,
  });
  if (correspondent) errors.correspondentName = correspondent;

  const admin = emailOrPhone(people.adminContact, "the admin contact");
  if (admin) errors.adminContact = admin;

  if (people.financeContact.trim().length > 0) {
    const finance = emailOrPhone(people.financeContact, "the finance contact");
    if (finance) errors.financeContact = finance;
  }

  if (people.phone.trim().length > 0) {
    const phoneError = phone(people.phone, "your institution phone number");
    if (phoneError) errors.phone = phoneError;
  }

  if (people.email.trim().length > 0) {
    const emailError = email(people.email, "your institution email");
    if (emailError) errors.email = emailError;
  }

  const site = website(people.website);
  if (site) errors.website = site;

  return { errors, warnings: {} };
}

function validateConfiguration(configuration: ConfigurationForm): StepValidation {
  const errors: ErrorMap = {};

  if (configuration.language.trim().length === 0) errors.language = "Choose a default language.";
  if (configuration.timezone.trim().length === 0) errors.timezone = "Choose a time zone.";
  if (configuration.dateFormat.trim().length === 0) errors.dateFormat = "Choose a date format.";
  if (configuration.currency.trim().length === 0) errors.currency = "Choose a currency.";

  const SATURDAY_RULES = ["none", "second", "first-third", "second-fourth"];
  if (!SATURDAY_RULES.includes(configuration.saturdayOff)) {
    errors.saturdayOff = "Choose which Saturdays are holidays.";
  }

  if (configuration.workingWeek.length === 0) {
    errors.workingWeek = "Select at least one working day.";
  }

  const start = time(configuration.startTime, "the institution start time");
  if (start) errors.startTime = start;

  const end = time(configuration.endTime, "the institution end time");
  if (end) errors.endTime = end;

  const ordering = laterThan(
    configuration.endTime,
    configuration.startTime,
    "The end time must be later than the start time.",
  );
  if (ordering) errors.endTime = ordering;

  return { errors, warnings: {} };
}

function validateBranding(branding: BrandingForm): StepValidation {
  const errors: ErrorMap = {};
  const warnings: ErrorMap = {};

  if (branding.primaryColor.trim().length > 0) {
    const color = hexColor(branding.primaryColor);
    if (color) {
      errors.primaryColor = color;
    } else {
      const contrast = contrastOnWhite(normalizeHex(branding.primaryColor));
      if (contrast !== null && contrast < 3) {
        warnings.primaryColor =
          "This colour is hard to read on white. Pick a darker shade for text and borders.";
      }
    }
  }

  return { errors, warnings };
}

const STEP_VALIDATORS: Record<number, (form: InstitutionForm) => StepValidation> = {
  2: (form) => validateType(form.identity),
  3: (form) => {
    const details = validateIdentity(form.identity, form.location.countryCode);
    const address = validateAddress(form.identity);
    return { errors: { ...details.errors, ...address.errors }, warnings: {} };
  },
  4: (form) => validateLocation(form.location),
  5: (form) => validatePeople(form.people),
  6: (form) => validateConfiguration(form.configuration),
  7: (form) => validateBranding(form.branding),
};

export function validateStep(step: number, form: InstitutionForm): StepValidation {
  return STEP_VALIDATORS[step]?.(form) ?? ok();
}
