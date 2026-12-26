# CI execution time

One measurable saving in `.github/workflows/ci.yml` is **0.962884 seconds per successful frontend job** on this VM. Omit the standalone `pnpm tsc --noEmit` step and keep `pnpm build`. The build runs `tsc && vite build` with the same tsconfig.json setting noEmit to true. Type errors still fail the job, after tests. Five standalone timings range from 0.882394 to 1.010597 seconds. The retained build takes 1.611622 seconds. See baseline.json for raw wall times. This estimate excludes queue time and depends on runner and tool versions.

The workflow caches pnpm and Cargo (src-tauri). It uses parallel jobs, no Nix, no forced serial builds and no source-built CI tools. System packages install via apt each run. PR concurrency cancellation and explicit job timeouts are absent. Their benefit depends on overlapping or stalled runs, so neither contributes to the estimate. All action references use release tags listed in actions.lock. Documentation only.

WORKFLOW_ACTIONS_LOCK_NEEDED: no
