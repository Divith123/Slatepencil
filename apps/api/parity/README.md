# Parity fixtures and their generators

`fixtures/` holds what the retired NestJS API produced on 200 seeded inputs per rule. The Rust tests in `crates/*/tests/` (the `parity_*` files, and `domain-institution`'s grouped by area) and `services/api/tests/parity/` replay them through `parity-kit`. The fixtures are the only oracle left in the repository; do not edit them by hand.

`gen/*.ts` are the programs that wrote the fixtures. They import the NestJS source from `parity/legacy/` (`legacy/src/...` in their labels and in Rust doc comments means a file of the retired NestJS API). That directory is not in the repository. To regenerate:

1. Restore the NestJS tree into `parity/legacy/` from the commit that last contained it, or from an archive of it:
   `mkdir -p parity/legacy && git archive <commit> apps/api | tar -x -C parity/legacy --strip-components=2`
2. Restore and install the retired backend's dependencies from that same snapshot, including its `@repo/shared` library. The current portal helpers in `apps/web/src/lib/domain` and the cross-runtime institution package cover imports in the current fixture generators.
3. `pnpm --filter api run parity:gen` and `pnpm --filter api run parity:data` from `apps/api`.

None of these steps has been run since the NestJS API was removed.

The generators run on Node through `tsx`, with one exception. `gen/money-data.ts` reads the ICU data of the JavaScript engine, and the committed `crates/domain-core/src/money/currency_data.rs` is Bun's: Node 24.22 lists 162 currencies where that file has 306 rows, and gives AFN and ALL no minor units where it gives two. The script therefore refuses to run on Node and is not part of `parity:data`. `gen/collation-data.ts` writes the same table on Node as it did on Bun. `parity/legacy/` is git-ignored.

The mail templates moved to the current Slatepencil palette after the fixtures were frozen. `crates/domain-operations/tests/parity_mail.rs` maps those deliberate colour changes back to the legacy palette before comparing, so the frozen oracle still covers every other byte of the subject, text, structure and layout. The fixtures themselves are unchanged. Do not extend that mapping to text, links or layout changes; regenerate the fixtures from the legacy tree for those.

`fixtures/*.json` written before the move carry `apps/api/src/...` in their `legacy` label (a text for the reader that nothing compares). Regenerating rewrites it to `legacy/src/...`.
