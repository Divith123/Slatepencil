import {
  API_SCOPES,
  EVENT_TYPES,
  INTEGRATION_LIMITS,
  type ClientInput,
  type WebhookInput,
} from "./integrations.js";

const SCOPES = new Set<string>(API_SCOPES.map((one) => one.id));
const EVENTS = new Set<string>(EVENT_TYPES.map((one) => one.id));
const DAY = /^\d{4}-\d{2}-\d{2}$/;

/** What is wrong with an API client, in words; empty when it may be saved. */
export function clientProblems(input: ClientInput, today: string): string[] {
  const problems: string[] = [];
  const name = input.name.trim();
  if (name === "") problems.push("Give the key a name, such as the system that will use it.");
  if (name.length > INTEGRATION_LIMITS.name)
    problems.push(`Keep the name under ${INTEGRATION_LIMITS.name} characters.`);
  if (input.description.length > INTEGRATION_LIMITS.description)
    problems.push(`Keep the description under ${INTEGRATION_LIMITS.description} characters.`);
  if (input.scopes.length === 0) problems.push("Choose what the key may read.");
  if (input.scopes.some((scope) => !SCOPES.has(scope)))
    problems.push("One of those things to read does not exist.");
  if (new Set(input.scopes).size !== input.scopes.length)
    problems.push("The same thing to read is chosen twice.");
  if (input.expiresOn !== null) {
    if (!DAY.test(input.expiresOn)) problems.push("Choose the last day the key works.");
    else if (input.expiresOn < today)
      problems.push("Choose today or a later day for the key to end.");
    else if (input.expiresOn > addDays(today, INTEGRATION_LIMITS.keyDaysMax))
      problems.push("A key can last two years at the most. Rotate it before then.");
  }
  return problems;
}

/** What is wrong with a webhook, in words; empty when it may be saved. */
export function webhookProblems(
  input: WebhookInput,
  options: { allowInsecure: boolean },
): string[] {
  const problems: string[] = [];
  const name = input.name.trim();
  if (name === "") problems.push("Give the webhook a name, such as the system that receives it.");
  if (name.length > INTEGRATION_LIMITS.name)
    problems.push(`Keep the name under ${INTEGRATION_LIMITS.name} characters.`);
  if (input.events.length === 0) problems.push("Choose what it is told about.");
  if (input.events.some((event) => !EVENTS.has(event)))
    problems.push("One of those events does not exist.");
  if (new Set(input.events).size !== input.events.length)
    problems.push("The same event is chosen twice.");
  problems.push(...urlProblems(input.url, options.allowInsecure));
  return problems;
}

function urlProblems(text: string, allowInsecure: boolean): string[] {
  if (text.trim() === "") return ["Enter the address it is sent to."];
  if (text.length > INTEGRATION_LIMITS.url)
    return [`Keep the address under ${INTEGRATION_LIMITS.url} characters.`];
  const match = /^([a-z][a-z0-9+.-]*):\/\/([^/?#\s]*)([^\s]*)$/i.exec(text.trim());
  if (!match || match[2] === "")
    return ["Enter a full address, such as https://example.com/hooks."];
  const protocol = match[1]!.toLowerCase();
  if (protocol !== "https" && !(allowInsecure && protocol === "http"))
    return ["The address has to start with https://, so what is sent cannot be read on the way."];
  if (match[2]!.includes("@")) return ["Leave the user name and password out of the address."];
  if (match[3]!.includes("#")) return ["Leave the # part out of the address."];
  return [];
}

/** A day written `YYYY-MM-DD`, `days` after another. */
export function addDays(day: string, days: number): string {
  const date = new Date(`${day}T00:00:00.000Z`);
  date.setUTCDate(date.getUTCDate() + days);
  return date.toISOString().slice(0, 10);
}
