import { DATE_FORMATS as SUPPORTED_DATE_FORMATS, type DateFormat } from "@/lib/domain/calendar";
import type { SaturdayRule } from "../../_components/types";

export interface Choice {
  value: string;
  label: string;
  search?: string;
}

export const LANGUAGES: Choice[] = [
  { value: "en", label: "English" },
  { value: "hi", label: "हिन्दी", search: "Hindi" },
  { value: "bn", label: "বাংলা", search: "Bengali" },
  { value: "ta", label: "தமிழ்", search: "Tamil" },
  { value: "te", label: "తెలుగు", search: "Telugu" },
  { value: "mr", label: "मराठी", search: "Marathi" },
  { value: "kn", label: "ಕನ್ನಡ", search: "Kannada" },
  { value: "ml", label: "മലയാളം", search: "Malayalam" },
  { value: "gu", label: "ગુજરાતી", search: "Gujarati" },
  { value: "pa", label: "ਪੰਜਾਬੀ", search: "Punjabi" },
  { value: "ur", label: "اردو", search: "Urdu" },
  { value: "ne", label: "नेपाली", search: "Nepali" },
  { value: "si", label: "සිංහල", search: "Sinhala" },
  { value: "ar", label: "العربية", search: "Arabic" },
  { value: "es", label: "Español", search: "Spanish" },
  { value: "fr", label: "Français", search: "French" },
  { value: "de", label: "Deutsch", search: "German" },
  { value: "pt", label: "Português", search: "Portuguese" },
  { value: "nl", label: "Nederlands", search: "Dutch" },
  { value: "it", label: "Italiano", search: "Italian" },
  { value: "ru", label: "Русский", search: "Russian" },
  { value: "tr", label: "Türkçe", search: "Turkish" },
  { value: "zh", label: "中文", search: "Chinese" },
  { value: "ja", label: "日本語", search: "Japanese" },
  { value: "ko", label: "한국어", search: "Korean" },
  { value: "id", label: "Bahasa Indonesia", search: "Indonesian" },
  { value: "th", label: "ไทย", search: "Thai" },
  { value: "vi", label: "Tiếng Việt", search: "Vietnamese" },
  { value: "sw", label: "Kiswahili", search: "Swahili" },
];

const DATE_FORMAT_SEARCH: Record<DateFormat, string> = {
  "DD/MM/YYYY": "day first",
  "MM/DD/YYYY": "month first",
  "YYYY-MM-DD": "iso year first",
  "DD-MM-YYYY": "day first dashes",
  "YYYY/MM/DD": "year first",
  "D/M/YY": "short",
};

/** The formats the API accepts (`@/lib/domain/calendar`), as choices. */
export const DATE_FORMATS: Choice[] = SUPPORTED_DATE_FORMATS.map((value) => ({
  value,
  label: value,
  search: DATE_FORMAT_SEARCH[value],
}));

export interface WeekDay {
  id: "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";
  short: string;
  label: string;
}

export const WEEK_DAYS: WeekDay[] = [
  { id: "mon", short: "Mon", label: "Monday" },
  { id: "tue", short: "Tue", label: "Tuesday" },
  { id: "wed", short: "Wed", label: "Wednesday" },
  { id: "thu", short: "Thu", label: "Thursday" },
  { id: "fri", short: "Fri", label: "Friday" },
  { id: "sat", short: "Sat", label: "Saturday" },
  { id: "sun", short: "Sun", label: "Sunday" },
];

export const SATURDAY_RULES: { value: SaturdayRule; label: string }[] = [
  { value: "none", label: "Every Saturday works" },
  { value: "second", label: "2nd Saturday is a holiday" },
  { value: "first-third", label: "1st and 3rd are holidays" },
  { value: "second-fourth", label: "2nd and 4th are holidays" },
];

export const DEFAULT_WORKING_WEEK: WeekDay["id"][] = ["mon", "tue", "wed", "thu", "fri"];

/** Countries whose week runs Sunday to Thursday. */
const SUNDAY_TO_THURSDAY = new Set([
  "SA",
  "KW",
  "QA",
  "BH",
  "OM",
  "JO",
  "IQ",
  "EG",
  "DZ",
  "IL",
  "BD",
  "YE",
  "SY",
]);
/** Countries whose week runs Saturday to Wednesday. */
const SATURDAY_TO_WEDNESDAY = new Set(["IR", "AF"]);
/** Countries where teaching goes on six days. */
const SIX_DAYS = new Set(["IN", "PK", "VN", "ID", "MM"]);

/**
 * The days an institution most likely works, before the person says otherwise: from the country's
 * week, and from whether it is the kind of place that teaches on a Saturday. A coaching centre in
 * India does; a pre-school or a skills institute does not.
 */
export function defaultWorkingWeek(
  countryCode: string,
  type: string | null,
  kind: string,
): WeekDay["id"][] {
  const country = countryCode.toUpperCase();
  if (SUNDAY_TO_THURSDAY.has(country)) return ["sun", "mon", "tue", "wed", "thu"];
  if (SATURDAY_TO_WEDNESDAY.has(country)) return ["sat", "sun", "mon", "tue", "wed"];
  const teachesSaturday =
    SIX_DAYS.has(country) &&
    (type === "school"
      ? kind !== "preschool"
      : type === "college" ||
        type === "university" ||
        (type === "training" && kind === "coaching"));
  return teachesSaturday ? [...DEFAULT_WORKING_WEEK, "sat"] : [...DEFAULT_WORKING_WEEK];
}

export function choiceLabel(choices: Choice[], value: string): string | null {
  return choices.find((choice) => choice.value === value)?.label ?? null;
}
