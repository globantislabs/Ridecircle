# RideCircle — Handoff Notes

## Where things are
- Project source + git history: /home/z/my-project/ridecircle (main, pushed to
  github.com/globantislabs/Ridecircle)
- Zipped source: download/ridecircle-v1.0.zip (fresh, includes the Windows
  installer); standalone copy: download/install_and_run.bat
- Test evidence: download/e2e-test-results.txt (34/34 PASS),
  download/websocket-test-results.txt (ALL PASS), screenshots in
  download/screenshots/ (light + dark)
- Build/test scripts: /home/z/my-project/scripts/

## State (verified this session)
- cargo check clean on web + server targets
- cargo clippy CLEAN on both targets (all warnings fixed)
- cargo test: 30/30 domain unit tests pass
- All 10 screens + /admin console implemented (no stubs)

## Windows — one-click install & run
`install_and_run.bat` (repo root) auto-installs Rust + wasm32 target, the
MSVC linker (GNU fallback), and dx 0.7.11 (prebuilt binary, cargo fallback),
then serves on http://localhost:8080. Modes: default/dev, `prod`
(production build via scripts\deploy.bat), `check` (tests only). Idempotent.
Verified: the dx release asset `dx-x86_64-pc-windows-msvc.zip` exists at
v0.7.11 and contains a root-level dx.exe, matching the script.

## Admin account
There are NO admin env vars. The FIRST account registered becomes the
platform admin (role_for_new_user in src/server/auth.rs). Further admins can
be promoted in /admin → user roles.

## Run locally (2 commands)
cargo install dioxus-cli@0.7.11 --locked
dx serve --platform web
→ http://localhost:8080 · register the first user, that account is admin

## Continue in a follow-up message
Everything survives in this workspace (toolchain may need a reinstall; run
`bash /home/z/my-project/scripts/install_toolchain.sh`). Ask for any of:
1. Any screen change / new feature / bug — the codebase compiles clean on
   web + server targets with 30 unit tests guarding the core logic.
2. "Push to GitHub <owner>/<repo>" — provide the repo URL + a fine-grained
   PAT (Contents: read/write).
3. Native packaging (desktop/Android) — the route tree and server layer are
   already platform-gated for it.
