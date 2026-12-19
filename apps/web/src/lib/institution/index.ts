export {
  INSTITUTION_TYPES,
  KINDS,
  defaultKind,
  describeInstitution,
  isKindOf,
  kindOr,
  readKind,
  type InstitutionType,
  type KindOption,
} from "./kinds.js";
export {
  CREDIT_SYSTEMS,
  EMPTY_REGISTRATION,
  TERM_SYSTEMS,
  affiliationWords,
  defaultCreditSystem,
  defaultTermSystem,
  effectiveRegistration,
  governmentIdRule,
  levelsFor,
  readRegistration,
  registrationProblems,
  sanitizeRegistration,
  usesCredits,
  validateRegistration,
  type AffiliationWords,
  type GovernmentIdRule,
  type Registration,
} from "./registration.js";
export { termsFor, termsOfWorkspace } from "./terms.js";
export * from "./vocabulary/index.js";
