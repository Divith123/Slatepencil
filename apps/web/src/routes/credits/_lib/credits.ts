/**
 * The open-source projects this product is built with, as the credits page lists them. Each
 * license is read from the project's own package metadata, and each line says what the project
 * does here, so the page stays true as versions move.
 */

import {
  IconBook,
  IconCellphone,
  IconMap,
  IconPalette,
  IconServer,
  IconTerminal,
  IconWorld,
} from "@repo/ui";

export const CREDIT_GROUPS = [
  {
    title: "The web app",
    description: "What renders in the browser.",
    icon: IconWorld,
    color: "sky",
    projects: [
      {
        name: "Vite",
        href: "https://github.com/vitejs/vite",
        license: "MIT",
        use: "The development server and the build of the web app.",
      },
      {
        name: "TanStack Router",
        href: "https://github.com/TanStack/router",
        license: "MIT",
        use: "Routing between the screens, and loading each screen's data before it opens.",
      },
      {
        name: "React",
        href: "https://github.com/facebook/react",
        license: "MIT",
        use: "The library every screen is drawn with.",
      },
      {
        name: "react-intl",
        href: "https://github.com/formatjs/formatjs",
        license: "BSD-3-Clause",
        use: "Formats numbers, dates and plurals in the reader's language.",
      },
      {
        name: "better-auth",
        href: "https://github.com/better-auth/better-auth",
        license: "MIT",
        use: "Sign-in and sessions: passwords, passkeys and single sign-on.",
      },
      {
        name: "react-markdown",
        href: "https://github.com/remarkjs/react-markdown",
        license: "MIT",
        use: "Renders the assistant's replies.",
      },
      {
        name: "Papa Parse",
        href: "https://github.com/mholt/PapaParse",
        license: "MIT",
        use: "Reads the CSV files in the bulk import.",
      },
      {
        name: "read-excel-file",
        href: "https://github.com/catamphetamine/read-excel-file",
        license: "MIT",
        use: "Reads the spreadsheet files in the bulk import.",
      },
      {
        name: "write-excel-file",
        href: "https://github.com/catamphetamine/write-excel-file",
        license: "MIT",
        use: "Writes the spreadsheets the import hands back.",
      },
      {
        name: "react-qr-code",
        href: "https://github.com/rosskhanas/react-qr-code",
        license: "MIT",
        use: "Draws the code printed on each certificate.",
      },
    ],
  },
  {
    title: "The API",
    description: "What runs on the server.",
    icon: IconServer,
    color: "violet",
    projects: [
      {
        name: "Tokio",
        href: "https://github.com/tokio-rs/tokio",
        license: "MIT",
        use: "The runtime the API and its background workers run on.",
      },
      {
        name: "Axum",
        href: "https://github.com/tokio-rs/axum",
        license: "MIT",
        use: "The HTTP framework behind every endpoint.",
      },
      {
        name: "SQLx",
        href: "https://github.com/launchbadge/sqlx",
        license: "MIT OR Apache-2.0",
        use: "Talks to PostgreSQL with explicit SQL, and applies the migrations.",
      },
      {
        name: "utoipa",
        href: "https://github.com/juhaku/utoipa",
        license: "MIT OR Apache-2.0",
        use: "Describes the API so the web app's client is generated from it.",
      },
      {
        name: "PostgreSQL",
        href: "https://www.postgresql.org",
        license: "PostgreSQL License",
        use: "The database every record is kept in.",
      },
      {
        name: "Drizzle ORM",
        href: "https://github.com/drizzle-team/drizzle-orm",
        license: "Apache-2.0",
        use: "Reads and writes the sign-in tables for better-auth.",
      },
      {
        name: "postgres",
        href: "https://github.com/porsager/postgres",
        license: "Unlicense",
        use: "The driver the sign-in host connects to PostgreSQL with.",
      },
      {
        name: "Nodemailer",
        href: "https://github.com/nodemailer/nodemailer",
        license: "MIT-0",
        use: "Sends the sign-in e-mail.",
      },
      {
        name: "ioredis",
        href: "https://github.com/redis/ioredis",
        license: "MIT",
        use: "The Redis client, used when the cache is switched on.",
      },
    ],
  },
  {
    title: "Slatepencil UI",
    description: "The components, tokens and styling every screen is made of.",
    icon: IconPalette,
    color: "pink",
    projects: [
      {
        name: "Base UI",
        href: "https://github.com/mui/base-ui",
        license: "MIT",
        use: "The unstyled parts Slatepencil UI builds on: menus, dialogs, popovers and the rest.",
      },
      {
        name: "Remix Icon",
        href: "https://github.com/Remix-Design/RemixIcon",
        license: "Remix Icon License 1.0",
        use: "The icon set.",
      },
      {
        name: "boring-avatars",
        href: "https://github.com/boringdesigners/boring-avatars",
        license: "MIT",
        use: "Generates the avatar shown when a person has no photo.",
      },
      {
        name: "react-datepicker",
        href: "https://github.com/Hacker0x01/react-datepicker",
        license: "MIT",
        use: "The calendar inside the date fields.",
      },
      {
        name: "react-imask",
        href: "https://github.com/uNmAnNeR/imaskjs",
        license: "MIT",
        use: "The masks behind the time and phone fields.",
      },
      {
        name: "date-fns",
        href: "https://github.com/date-fns/date-fns",
        license: "MIT",
        use: "Date maths and formatting.",
      },
      {
        name: "Motion",
        href: "https://github.com/motiondivision/motion",
        license: "MIT",
        use: "The entrances, exits and transitions of panels, dialogs and lists.",
      },
      {
        name: "clsx",
        href: "https://github.com/lukeed/clsx",
        license: "MIT",
        use: "Assembles the style names on every element.",
      },
      {
        name: "Zod",
        href: "https://github.com/colinhacks/zod",
        license: "MIT",
        use: "Checks the shape of data at the edges.",
      },
      {
        name: "Uppy",
        href: "https://github.com/transloadit/uppy",
        license: "MIT",
        use: "Handles file uploads, with progress and cancellation.",
      },
      {
        name: "driver.js",
        href: "https://github.com/nilbuild/driver.js",
        license: "MIT",
        use: "Drives the guided tours.",
      },
      {
        name: "party-js",
        href: "https://github.com/yiliansource/party-js",
        license: "MIT",
        use: "The confetti on a celebration.",
      },
      {
        name: "page-mascot",
        href: "https://github.com/nilbuild/page-mascot",
        license: "MIT",
        use: "The characters that watch the pointer and appear above empty screens.",
      },
      {
        name: "@foleyjs/core",
        href: "https://github.com/eakbulut/foley",
        license: "MIT",
        use: "Powers the in-app feedback recorder.",
      },
    ],
  },
  {
    title: "Country and currency data",
    description: "Where the places, money and time zones come from.",
    icon: IconMap,
    color: "turquoise",
    projects: [
      {
        name: "Country State City",
        href: "https://github.com/dr5hn/countrystatecity-npm",
        license: "ODbL-1.0",
        use: "Country, currency, dialling code, time zone and postal data, under the Open Database License.",
      },
    ],
  },
  {
    title: "Typefaces",
    description: "Drawn by their designers, self-hosted by the build.",
    icon: IconBook,
    color: "amber",
    projects: [
      {
        name: "Noto Sans",
        href: "https://github.com/notofonts",
        license: "SIL OFL 1.1",
        use: "The interface typeface and its script-specific families.",
      },
      {
        name: "Noto Sans Mono",
        href: "https://github.com/notofonts/latin-greek-cyrillic",
        license: "SIL OFL 1.1",
        use: "The typeface for code and figures.",
      },
    ],
  },
  {
    title: "The mobile app",
    description: "The app for phones.",
    icon: IconCellphone,
    color: "green",
    projects: [
      {
        name: "Expo",
        href: "https://github.com/expo/expo",
        license: "MIT",
        use: "Builds and ships the mobile app.",
      },
      {
        name: "React Native",
        href: "https://github.com/facebook/react-native",
        license: "MIT",
        use: "Draws the mobile app's screens.",
      },
      {
        name: "expo-router",
        href: "https://github.com/expo/expo",
        license: "MIT",
        use: "The mobile app's navigation.",
      },
    ],
  },
  {
    title: "The tooling",
    description: "What builds, checks and keeps the code honest.",
    icon: IconTerminal,
    color: "gray",
    projects: [
      {
        name: "pnpm",
        href: "https://github.com/pnpm/pnpm",
        license: "MIT",
        use: "Installs the workspaces and runs their scripts.",
      },
      {
        name: "tsx",
        href: "https://github.com/privatenumber/tsx",
        license: "MIT",
        use: "Runs the TypeScript scripts and the sign-in host while developing.",
      },
      {
        name: "Turborepo",
        href: "https://github.com/vercel/turborepo",
        license: "MIT",
        use: "Builds and caches the workspaces together.",
      },
      {
        name: "TypeScript",
        href: "https://github.com/microsoft/TypeScript",
        license: "Apache-2.0",
        use: "The language everything is written in.",
      },
      {
        name: "Vitest",
        href: "https://github.com/vitest-dev/vitest",
        license: "MIT",
        use: "Runs the tests.",
      },
      {
        name: "ESLint",
        href: "https://eslint.org/",
        license: "MIT",
        use: "Checks JavaScript and TypeScript.",
      },
      {
        name: "Prettier",
        href: "https://prettier.io/",
        license: "MIT",
        use: "Formats the code.",
      },
      {
        name: "Changesets",
        href: "https://github.com/changesets/changesets",
        license: "MIT",
        use: "Tracks package versions and changelogs.",
      },
      {
        name: "Playwright",
        href: "https://github.com/microsoft/playwright",
        license: "Apache-2.0",
        use: "Drives a real browser to check the app.",
      },
    ],
  },
];
