# Nextclade Web continues an analysis after the input fails to parse

## Problem

When the query sequences fail to parse in Nextclade Web (for example a file with invalid text after the first records), the parser worker reports the error, marks the analysis as failed, and then completes as if parsing had succeeded. The launcher then waits for the analysis pool and starts tree building, after it has already set the `failed` status and terminated the pool.

The status that the user sees after this point depends on how the thread pool behaves once terminated; this was not traced.

## Code

- The worker catches the error, reports it through the observable, then calls `onComplete`: [packages/nextclade-web/src/workers/nextcladeWasm.worker.ts#L130-L141](../../packages/nextclade-web/src/workers/nextcladeWasm.worker.ts#L130-L141)
- The parser thread awaits only the worker call, so the error does not reject it: [packages/nextclade-web/src/workers/FastaParserThread.ts#L27-L34](../../packages/nextclade-web/src/workers/FastaParserThread.ts#L27-L34)
- The launcher continues to `pool.completed()`, `buildingTree`, and `done`: [packages/nextclade-web/src/workers/launcher.worker.ts#L65-L89](../../packages/nextclade-web/src/workers/launcher.worker.ts#L65-L89)

## Fix direction

Make the parser operation reject on the first stream error, so that `launch` reports the error once, sets `failed`, and skips pool completion and tree building.
