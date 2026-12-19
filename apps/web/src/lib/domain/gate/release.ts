/**
 * Who may collect a child, and the one decision the gate rests on: whether to hand a child over.
 * A person who is barred is never handed a child; anything not clearly in order is held for a
 * supervisor, and the decision is made here and nowhere else so the screens and the server cannot
 * disagree.
 */

import { coversMoment, windowProblems, type Moment } from "../calendar/window.js";
import { PICKUP_EFFECTS, type PickupEffect, type PickupWindow } from "./window.js";

/* --------------------------------------------------------------------- who may collect a child */

/** A pickup permission as the release rule reads it. */
export interface PickupGrant extends PickupWindow {
  id: string;
  effect: PickupEffect;
  personName: string;
  /** The guardian record the person was picked from, when they were. */
  guardianId: string | null;
  /** Withdrawn by someone with the authority; a withdrawn permission counts for nothing. */
  revoked: boolean;
}

export interface Claimant {
  name: string;
  guardianId: string | null;
}

/** A name as it is compared: letters only in their lower case, one space between words. */
export const nameKey = (name: string): string =>
  name
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s]/gu, "")
    .replace(/\s+/g, " ")
    .trim();

/** Whether two records name the same person: the same guardian record, or the same name. */
export function samePerson(a: Claimant, b: Claimant): boolean {
  if (a.guardianId !== null && b.guardianId !== null && a.guardianId === b.guardianId) return true;
  const left = nameKey(a.name);
  return left !== "" && left === nameKey(b.name);
}

const personOf = (grant: PickupGrant): Claimant => ({
  name: grant.personName,
  guardianId: grant.guardianId,
});

const live = (grant: PickupGrant): boolean => !grant.revoked;

/** The permissions that bar someone at this moment. */
export function barsNow(grants: readonly PickupGrant[], now: Moment): PickupGrant[] {
  return grants.filter(
    (grant) => live(grant) && grant.effect === "deny" && coversMoment(grant, now),
  );
}

/**
 * Who may collect the child at this moment: the people with a permission that holds now, less
 * anyone a bar holds against now. Barring someone wins over every permission they hold.
 */
export function authorisedNow(grants: readonly PickupGrant[], now: Moment): PickupGrant[] {
  const bars = barsNow(grants, now);
  return grants.filter(
    (grant) =>
      live(grant) &&
      grant.effect === "allow" &&
      coversMoment(grant, now) &&
      !bars.some((bar) => samePerson(personOf(bar), personOf(grant))),
  );
}

export type HoldReason =
  | "not_registered"
  | "barred"
  | "already_out"
  | "pending_hold"
  | "not_authorised"
  | "outside_window"
  | "id_not_checked";

/** What the officer is told, and what the supervisor reads, for each reason a release was held. */
export function holdMessage(reason: HoldReason, who: string): string {
  switch (reason) {
    case "not_registered":
      return "They are not on the register any more.";
    case "barred":
      return `${who} is not allowed to collect them.`;
    case "already_out":
      return "They have already been released and have not come back.";
    case "pending_hold":
      return "Another release for them is already waiting for a decision.";
    case "not_authorised":
      return `Nobody has authorised ${who} to collect them.`;
    case "outside_window":
      return `${who} is authorised, but not at this time.`;
    case "id_not_checked":
      return `${who}'s identity was not checked.`;
  }
}

export interface ReleaseAsk {
  grants: readonly PickupGrant[];
  /** The permission the officer picked from the list of who may collect, or null for someone else. */
  grantId: string | null;
  /** The name given when no permission was picked. */
  name: string;
  idChecked: boolean;
  registered: boolean;
  /** The child was released today and has not come back. */
  alreadyOut: boolean;
  /** Another release for the child is waiting for a supervisor. */
  holdOpen: boolean;
  now: Moment;
}

export type ReleaseDecision =
  | { outcome: "release"; grantId: string; who: string }
  | { outcome: "hold"; reason: HoldReason; who: string };

/**
 * Decides a release at the gate. A child is only handed over when every check passes, and a person
 * who is barred is never released to, whatever else is true. Anything that is not clearly in order
 * is a hold for a supervisor to decide: never a release, and never a quiet refusal.
 *
 * Who is collecting is settled first. A permission picked from the list stands for its own person
 * and the name typed beside it is not read, so one person's permission cannot be used for someone
 * else; a name typed with no permission is matched against the permissions by name. Then the
 * question is whether any permission that person holds applies at this moment, since someone may
 * hold one for weekdays and another for a single Saturday.
 */
export function decideRelease(ask: ReleaseAsk): ReleaseDecision {
  const picked =
    ask.grantId === null ? null : (ask.grants.find((grant) => grant.id === ask.grantId) ?? null);
  const claimant: Claimant = picked ? personOf(picked) : { name: ask.name, guardianId: null };
  const who = claimant.name.trim() || "That person";
  const hold = (reason: HoldReason): ReleaseDecision => ({ outcome: "hold", reason, who });

  if (!ask.registered) return hold("not_registered");
  if (barsNow(ask.grants, ask.now).some((bar) => samePerson(personOf(bar), claimant))) {
    return hold("barred");
  }
  if (ask.alreadyOut) return hold("already_out");
  if (ask.holdOpen) return hold("pending_hold");

  // A permission that was named but is not one that allows, or is withdrawn, authorises nobody.
  if (ask.grantId !== null && (picked === null || !live(picked) || picked.effect !== "allow")) {
    return hold("not_authorised");
  }

  const theirs = ask.grants.filter(
    (grant) => live(grant) && grant.effect === "allow" && samePerson(personOf(grant), claimant),
  );
  const holding = theirs.find((grant) => coversMoment(grant, ask.now));
  if (!holding) return hold(theirs.length > 0 ? "outside_window" : "not_authorised");
  if (!ask.idChecked) return hold("id_not_checked");
  return { outcome: "release", grantId: holding.id, who };
}

/** What stops a permission from being saved, in words for the person filling it in. */
export function permissionProblems(
  input: PickupWindow & {
    effect: string;
    personName: string;
    note: string;
  },
): string[] {
  const problems: string[] = [];
  if (!PICKUP_EFFECTS.includes(input.effect as PickupEffect)) {
    problems.push("Say whether this person may collect them or is barred.");
  }
  if (input.personName.trim() === "") problems.push("Give the name of the person.");
  if (input.effect === "deny" && input.note.trim() === "") {
    problems.push("Say why they are barred, so the next person to read it understands.");
  }
  problems.push(...windowProblems(input));
  return problems;
}
