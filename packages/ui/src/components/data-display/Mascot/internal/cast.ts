/*
 * The cast: every character Slatepencil draws, what it stands for, and its two sheets (page-mascot,
 * MIT). A screen picks the character whose meaning matches what it is empty of; the meaning is
 * the reason the character is there, so two kinds of empty never share one. The sheets are
 * resolved by the bundler and fetched only when a screen shows that character.
 */

import { SERVICES } from "./cast-services";
import { sheets } from "./sheets";

export const CAST = {
  ...SERVICES,
  /* People of the institution */
  cap: {
    label: "pupil",
    meaning: "A learner in a cap: the students of the register.",
    ...sheets(
      new URL("../../../../assets/mascot/cap-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/cap-reactions.webp", import.meta.url),
    ),
  },
  granny: {
    label: "grandmother",
    meaning: "Family at home: the guardians a learner goes back to.",
    ...sheets(
      new URL("../../../../assets/mascot/granny-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/granny-reactions.webp", import.meta.url),
    ),
  },
  grandpa: {
    label: "grandfather",
    meaning: "Someone who remembers: years gone by, a learner's history.",
    ...sheets(
      new URL("../../../../assets/mascot/grandpa-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/grandpa-reactions.webp", import.meta.url),
    ),
  },
  beard: {
    label: "colleague",
    meaning: "A grown-up at work: the staff of the institution.",
    ...sheets(
      new URL("../../../../assets/mascot/beard-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/beard-reactions.webp", import.meta.url),
    ),
  },
  glasses: {
    label: "teacher",
    meaning: "A teacher behind her glasses: whose lessons the week holds.",
    ...sheets(
      new URL("../../../../assets/mascot/glasses-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/glasses-reactions.webp", import.meta.url),
    ),
  },
  nurse: {
    label: "nurse",
    meaning: "Someone who helps when asked: requests waiting for an answer.",
    ...sheets(
      new URL("../../../../assets/mascot/nurse-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/nurse-reactions.webp", import.meta.url),
    ),
  },
  bear: {
    label: "bear",
    meaning: "A parent bear waiting for its cubs: children not yet linked to a parent.",
    ...sheets(
      new URL("../../../../assets/mascot/bear-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/bear-reactions.webp", import.meta.url),
    ),
  },

  /* Admissions */
  postbot: {
    label: "postbox",
    meaning: "A postbox: enquiries arrive in it.",
    ...sheets(
      new URL("../../../../assets/mascot/postbot-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/postbot-reactions.webp", import.meta.url),
    ),
  },
  deer: {
    label: "fawn",
    meaning: "A fawn finding its feet: newcomers applying to join.",
    ...sheets(
      new URL("../../../../assets/mascot/deer-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/deer-reactions.webp", import.meta.url),
    ),
  },

  /* Structure and the school day */
  builder: {
    label: "builder",
    meaning: "A builder in a hard hat: groups and sections still to be put up.",
    ...sheets(
      new URL("../../../../assets/mascot/builder-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/builder-reactions.webp", import.meta.url),
    ),
  },
  scientist: {
    label: "scientist",
    meaning: "A scientist in goggles: the subjects that are taught.",
    ...sheets(
      new URL("../../../../assets/mascot/scientist-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/scientist-reactions.webp", import.meta.url),
    ),
  },
  clockwork: {
    label: "clock",
    meaning: "A wound-up clock: the periods that divide the day.",
    ...sheets(
      new URL("../../../../assets/mascot/clockwork-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/clockwork-reactions.webp", import.meta.url),
    ),
  },
  crt: {
    label: "screen",
    meaning: "A screen with nothing on it yet: a timetable to be drawn.",
    ...sheets(
      new URL("../../../../assets/mascot/crt-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/crt-reactions.webp", import.meta.url),
    ),
  },
  sloth: {
    label: "sloth",
    meaning: "A sloth on a slow day: no lessons that need covering.",
    ...sheets(
      new URL("../../../../assets/mascot/sloth-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/sloth-reactions.webp", import.meta.url),
    ),
  },
  sheep: {
    label: "sheep",
    meaning: "Slatepencil's flock goes up the mountain each spring: a new academic year.",
    ...sheets(
      new URL("../../../../assets/mascot/sheep-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/sheep-reactions.webp", import.meta.url),
    ),
  },

  /* Attendance */
  penguin: {
    label: "penguin",
    meaning: "Penguins stand in a line to be counted: the register.",
    ...sheets(
      new URL("../../../../assets/mascot/penguin-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/penguin-reactions.webp", import.meta.url),
    ),
  },
  koala: {
    label: "koala",
    meaning: "A koala asleep in its tree: a day the institution is closed.",
    ...sheets(
      new URL("../../../../assets/mascot/koala-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/koala-reactions.webp", import.meta.url),
    ),
  },

  hedgehog: {
    label: "hedgehog",
    meaning: "A hedgehog working steadily along its row: a syllabus taught topic by topic.",
    ...sheets(
      new URL("../../../../assets/mascot/hedgehog-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/hedgehog-reactions.webp", import.meta.url),
    ),
  },

  /* Exams and results */
  wizard: {
    label: "wizard",
    meaning: "A wise old examiner: exams still to be set.",
    ...sheets(
      new URL("../../../../assets/mascot/wizard-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/wizard-reactions.webp", import.meta.url),
    ),
  },
  scout: {
    label: "scout",
    meaning: "A scout collects badges: report cards and results still to come.",
    ...sheets(
      new URL("../../../../assets/mascot/scout-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/scout-reactions.webp", import.meta.url),
    ),
  },
  tv: {
    label: "quiz screen",
    meaning: "A quiz show on a small screen: the questions of the question bank.",
    ...sheets(
      new URL("../../../../assets/mascot/tv-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/tv-reactions.webp", import.meta.url),
    ),
  },
  ballerina: {
    label: "dancer",
    meaning: "A dancer keeps to a set order of steps: the blueprints a paper is drawn by.",
    ...sheets(
      new URL("../../../../assets/mascot/ballerina-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/ballerina-reactions.webp", import.meta.url),
    ),
  },
  skater: {
    label: "skater",
    meaning: "A skater traces a clean line across the ice: a paper drawn from the question bank.",
    ...sheets(
      new URL("../../../../assets/mascot/skater-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/skater-reactions.webp", import.meta.url),
    ),
  },

  /* Money */
  redpanda: {
    label: "red panda",
    meaning: "A red panda holds out a helping paw: applications for a scholarship.",
    ...sheets(
      new URL("../../../../assets/mascot/redpanda-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/redpanda-reactions.webp", import.meta.url),
    ),
  },
  bunny: {
    label: "bunny",
    meaning: "A bunny hops towards a prize: the scholarships on offer.",
    ...sheets(
      new URL("../../../../assets/mascot/bunny-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/bunny-reactions.webp", import.meta.url),
    ),
  },
  pirate: {
    label: "pirate",
    meaning: "Keeper of the treasure chest: fees charged and owed.",
    ...sheets(
      new URL("../../../../assets/mascot/pirate-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/pirate-reactions.webp", import.meta.url),
    ),
  },
  hamster: {
    label: "hamster",
    meaning: "A hamster stores away what it is given: payments received.",
    ...sheets(
      new URL("../../../../assets/mascot/hamster-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/hamster-reactions.webp", import.meta.url),
    ),
  },
  chef: {
    label: "chef",
    meaning: "A chef writes the menu: the fee structure, what each thing costs.",
    ...sheets(
      new URL("../../../../assets/mascot/chef-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/chef-reactions.webp", import.meta.url),
    ),
  },

  /* Certificates */
  lantern: {
    label: "lantern",
    meaning: "A lantern held up to a paper: certificates issued, which anyone can check.",
    ...sheets(
      new URL("../../../../assets/mascot/lantern-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/lantern-reactions.webp", import.meta.url),
    ),
  },
  panda: {
    label: "panda",
    meaning: "Black on white, like ink on paper: the wording a certificate is printed with.",
    ...sheets(
      new URL("../../../../assets/mascot/panda-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/panda-reactions.webp", import.meta.url),
    ),
  },

  /* When there is no answer */
  pug: {
    label: "pug",
    meaning: "A pug sniffed everywhere and found nothing: no results for a search.",
    ...sheets(
      new URL("../../../../assets/mascot/pug-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/pug-reactions.webp", import.meta.url),
    ),
  },
  toaster: {
    label: "toaster",
    meaning: "An appliance that did not work: something failed to load.",
    ...sheets(
      new URL("../../../../assets/mascot/toaster-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/toaster-reactions.webp", import.meta.url),
    ),
  },
  astronaut: {
    label: "astronaut",
    meaning: "Lost in space: a page that does not exist.",
    ...sheets(
      new URL("../../../../assets/mascot/astronaut-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/astronaut-reactions.webp", import.meta.url),
    ),
  },
  frog: {
    label: "frog",
    meaning: "A frog alone on its lily pad: a learner not placed in a group yet.",
    ...sheets(
      new URL("../../../../assets/mascot/frog-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/frog-reactions.webp", import.meta.url),
    ),
  },
  fox: {
    label: "fox",
    meaning: "The fox that greets you when everything is in place: setup done.",
    ...sheets(
      new URL("../../../../assets/mascot/fox-directions.webp", import.meta.url),
      new URL("../../../../assets/mascot/fox-reactions.webp", import.meta.url),
    ),
  },
} as const;
