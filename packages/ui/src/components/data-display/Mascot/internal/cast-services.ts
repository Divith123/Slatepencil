import { sheets } from "./sheets";

/** The characters for what the institution runs day to day: shelves, buses, messages, settings. */
export const SERVICES = {
  /* Library and transport */
  owl: {
    label: "owl",
    meaning: "An owl reads late into the night: the books on the shelf.",
    ...sheets(
      new URL("../../../../assets/mascot/owl-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/owl-reactions.webp", import.meta.url),
    ),
  },
  raccoon: {
    label: "raccoon",
    meaning: "A raccoon borrows things and brings them back: copies out on loan.",
    ...sheets(
      new URL("../../../../assets/mascot/raccoon-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/raccoon-reactions.webp", import.meta.url),
    ),
  },
  rocket: {
    label: "rocket",
    meaning: "Something that carries people: the vehicles of the fleet.",
    ...sheets(
      new URL("../../../../assets/mascot/rocket-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/rocket-reactions.webp", import.meta.url),
    ),
  },
  drone: {
    label: "drone",
    meaning: "A drone flies its set path: the routes the buses run.",
    ...sheets(
      new URL("../../../../assets/mascot/drone-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/drone-reactions.webp", import.meta.url),
    ),
  },

  /* Talking to people */
  radio: {
    label: "radio",
    meaning: "A radio announces to everyone at once: notices.",
    ...sheets(
      new URL("../../../../assets/mascot/radio-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/radio-reactions.webp", import.meta.url),
    ),
  },
  otter: {
    label: "otter",
    meaning: "Otters hold hands so they never drift apart: meetings.",
    ...sheets(
      new URL("../../../../assets/mascot/otter-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/otter-reactions.webp", import.meta.url),
    ),
  },

  /* A record's own tabs */
  cat: {
    label: "cat",
    meaning: "A cat with nothing to do: no tasks waiting.",
    ...sheets(
      new URL("../../../../assets/mascot/cat-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/cat-reactions.webp", import.meta.url),
    ),
  },
  mouse: {
    label: "mouse",
    meaning: "A quiet mouse leaves little notes: notes on a record.",
    ...sheets(
      new URL("../../../../assets/mascot/mouse-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/mouse-reactions.webp", import.meta.url),
    ),
  },
  cube: {
    label: "box",
    meaning: "A box to keep things in: files attached to a record.",
    ...sheets(
      new URL("../../../../assets/mascot/cube-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/cube-reactions.webp", import.meta.url),
    ),
  },
  dino: {
    label: "dinosaur",
    meaning: "History starts somewhere: a timeline with nothing on it yet.",
    ...sheets(
      new URL("../../../../assets/mascot/dino-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/dino-reactions.webp", import.meta.url),
    ),
  },

  /* Settings and the system */
  gearbot: {
    label: "machine",
    meaning: "A machine that moves records in and out: imports and downloads.",
    ...sheets(
      new URL("../../../../assets/mascot/gearbot-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/gearbot-reactions.webp", import.meta.url),
    ),
  },
  knight: {
    label: "knight",
    meaning: "A knight keeps watch: the security log of who changed access.",
    ...sheets(
      new URL("../../../../assets/mascot/knight-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/knight-reactions.webp", import.meta.url),
    ),
  },
} as const;
