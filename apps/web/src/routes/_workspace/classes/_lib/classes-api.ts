import { apiArea } from "@/lib/api/client";
import type { SchoolClass } from "@/lib/directory/classes";

const send = apiArea("/v1/classes", "Something went wrong. Try again.");

const json = (body: unknown) => JSON.stringify(body);

async function readClass(response: Response): Promise<SchoolClass> {
  return ((await response.json()) as { class: SchoolClass }).class;
}

export interface NewClass {
  name: string;
  stage?: string | null;
}

export async function createClasses(
  classes: NewClass[],
  sections: string,
): Promise<{ created: SchoolClass[]; skipped: string[] }> {
  const response = await send("", { method: "POST", body: json({ classes, sections }) });
  return (await response.json()) as { created: SchoolClass[]; skipped: string[] };
}

export async function updateClass(
  id: string,
  changes: { name?: string; stage?: string | null },
): Promise<SchoolClass> {
  return readClass(
    await send(`/${encodeURIComponent(id)}`, { method: "PATCH", body: json(changes) }),
  );
}

export async function deleteClasses(ids: string[]): Promise<void> {
  await send("/delete", { method: "POST", body: json({ ids }) });
}

export async function addSections(classId: string, names: string[]): Promise<SchoolClass> {
  // One after another, so the sections keep the order they were typed in.
  const latest = await names.reduce<Promise<SchoolClass | null>>(async (previous, name) => {
    await previous;
    return readClass(
      await send(`/${encodeURIComponent(classId)}/sections`, {
        method: "POST",
        body: json({ name }),
      }),
    );
  }, Promise.resolve(null));
  if (!latest) throw new Error("Enter a name.");
  return latest;
}

export async function updateSection(
  sectionId: string,
  changes: { name?: string; classTeacherId?: string | null; capacity?: number | string | null },
): Promise<SchoolClass> {
  return readClass(
    await send(`/sections/${encodeURIComponent(sectionId)}`, {
      method: "PATCH",
      body: json(changes),
    }),
  );
}

export async function removeSection(sectionId: string): Promise<SchoolClass> {
  return readClass(await send(`/sections/${encodeURIComponent(sectionId)}`, { method: "DELETE" }));
}
