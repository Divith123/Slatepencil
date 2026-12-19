export const NOTO_SANS = [
  "Noto Sans Latin Variable",
  "Noto Sans Bengali Variable",
  "Noto Sans Devanagari Variable",
  "Noto Sans Gurmukhi Variable",
  "Noto Sans Gujarati Variable",
  "Noto Sans Oriya Variable",
  "Noto Sans Tamil Variable",
  "Noto Sans Telugu Variable",
  "Noto Sans Kannada Variable",
  "Noto Sans Malayalam Variable",
  "Noto Sans Ol Chiki Variable",
  "Noto Sans Meetei Mayek Variable",
  "Noto Sans Arabic Variable",
  "Noto Sans Variable",
]
  .map((family) => `"${family}"`)
  .join(", ");

export const NOTO_MONO = `"Noto Sans Mono Variable", ${NOTO_SANS}`;
