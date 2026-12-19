const FONT_TIMEOUT_MS = 1500;
const LATIN_FAMILY = '"Noto Sans Latin Variable"';

/** Give the packaged face time to load without holding the app open indefinitely on failure. */
export async function whenFontsReady(): Promise<void> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([
      Promise.all([
        document.fonts.load(`400 1em ${LATIN_FAMILY}`, "Slatepencil 0123456789"),
        document.fonts.load(`600 1em ${LATIN_FAMILY}`, "Slatepencil"),
      ]),
      new Promise<void>((resolve) => {
        timer = setTimeout(resolve, FONT_TIMEOUT_MS);
      }),
    ]);
  } catch (error) {
    console.warn("Slatepencil could not load the interface font.", error);
  } finally {
    clearTimeout(timer);
  }
}
