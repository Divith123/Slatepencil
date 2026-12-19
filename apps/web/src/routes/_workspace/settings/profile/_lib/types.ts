export type ThemeChoice = "system" | "light" | "dark";

/** The signed-in person's own profile, as the page shows it. */
export interface Profile {
  id: string;
  name: string;
  email: string;
  image: string | null;
  theme: ThemeChoice;
  twoFactorEnabled: boolean;
  /** Whether the account has a password to change; one that signs in some other way has none. */
  hasPassword: boolean;
}

/** One device signed in as this person. */
export interface Device {
  id: string;
  label: string;
  ipAddress: string;
  signedInAt: string;
  lastSeenAt: string;
  current: boolean;
}
