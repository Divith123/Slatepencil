/**
 * What the gate's permissions and text fields are limited to. A permission to collect a child holds
 * over a time window, which the calendar defines for everything that holds on some days and hours.
 */

import type { TimeWindow } from "../calendar/window.js";

export const GATE_LIMITS = {
  nameMax: 80,
  phoneMax: 40,
  organisationMax: 120,
  purposeMax: 200,
  hostMax: 80,
  badgeMax: 12,
  idSeenMax: 60,
  noteMax: 300,
  relationMax: 40,
  idHintMax: 120,
  /** Letters in a visitor's pass, without its dashes. */
  passLength: 12,
  /** The fewest letters a search for a child may start from, so the gate cannot browse the register. */
  lookupMin: 2,
  /** The most children one search answers with. */
  lookupMax: 8,
  logPageMax: 100,
} as const;

export const PICKUP_EFFECTS = ["allow", "deny"] as const;
export type PickupEffect = (typeof PICKUP_EFFECTS)[number];

/** When a pickup permission holds; each limit left empty does not limit. */
export type PickupWindow = TimeWindow;
