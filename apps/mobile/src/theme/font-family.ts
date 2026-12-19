import type { FontFaceName } from "./font-assets";

const latinFaces = {
  400: "NotoSans_400Regular",
  500: "NotoSans_500Medium",
  600: "NotoSans_600SemiBold",
  700: "NotoSans_700Bold",
} as const satisfies Record<number, FontFaceName>;

const scriptFaces = [
  [/\p{Script=Arabic}/u, "NotoSansArabic_400Regular", "NotoSansArabic_600SemiBold"],
  [/\p{Script=Bengali}/u, "NotoSansBengali_400Regular", "NotoSansBengali_600SemiBold"],
  [/\p{Script=Devanagari}/u, "NotoSansDevanagari_400Regular", "NotoSansDevanagari_600SemiBold"],
  [/\p{Script=Gujarati}/u, "NotoSansGujarati_400Regular", "NotoSansGujarati_600SemiBold"],
  [/\p{Script=Gurmukhi}/u, "NotoSansGurmukhi_400Regular", "NotoSansGurmukhi_600SemiBold"],
  [/\p{Script=Kannada}/u, "NotoSansKannada_400Regular", "NotoSansKannada_600SemiBold"],
  [/\p{Script=Malayalam}/u, "NotoSansMalayalam_400Regular", "NotoSansMalayalam_600SemiBold"],
  [/\p{Script=Meetei_Mayek}/u, "NotoSansMeeteiMayek_400Regular", "NotoSansMeeteiMayek_600SemiBold"],
  [/\p{Script=Ol_Chiki}/u, "NotoSansOlChiki_400Regular", "NotoSansOlChiki_600SemiBold"],
  [/\p{Script=Oriya}/u, "NotoSansOriya_400Regular", "NotoSansOriya_600SemiBold"],
  [/\p{Script=Tamil}/u, "NotoSansTamil_400Regular", "NotoSansTamil_600SemiBold"],
  [/\p{Script=Telugu}/u, "NotoSansTelugu_400Regular", "NotoSansTelugu_600SemiBold"],
] as const satisfies readonly (readonly [RegExp, FontFaceName, FontFaceName])[];

export function fontFamilyFor(weight: number, text?: string) {
  const script = text && scriptFaces.find(([characters]) => characters.test(text));
  if (script) return weight >= 600 ? script[2] : script[1];
  if (weight >= 650) return latinFaces[700];
  if (weight >= 600) return latinFaces[600];
  if (weight >= 500) return latinFaces[500];
  return latinFaces[400];
}
