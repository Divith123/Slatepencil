// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/data-records-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
//
// The list a download names in the address (`data-records/dto/data-records.dto.ts`) run through
// the legacy validation pipe on seeded input.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { ExportDatasetParam } = await import("../legacy/src/data-records/dto/data-records.dto.ts");
const { EXPORT_DATASETS } = await import("../../../web/src/lib/domain/data-records/index.ts");

const pipe = requestValidation();

const names = (r: Rng): string =>
  r.chance(0.5)
    ? r.pick(EXPORT_DATASETS)
    : r.pick([
        "",
        "Students",
        "students ",
        " students",
        "staff;drop table",
        "../students",
        "exams",
        "members",
        "fee_dues",
        "fee-dues\n",
        "BOOKS",
        "constructor",
        "__proto__",
        "toString",
      ]);

await writeFixtureAsync(
  "data_records_dto",
  "legacy/src/data-records/dto/data-records.dto.ts",
  (r) => ({ dataset: names(r) }),
  async (input) => {
    try {
      const value = await pipe.transform(
        { dataset: input.dataset },
        { type: "param", metatype: ExportDatasetParam },
      );
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  200,
);
