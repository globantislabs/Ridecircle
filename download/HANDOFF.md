# RideCircle — Handoff Notes

## Where things are
- Project source + git history: /home/z/my-project/ridecircle (2 commits, main)
- Zipped source: download/ridecircle-v1.0.zip
- Test evidence: download/e2e-test-results.txt (34/34 PASS),
  download/websocket-test-results.txt (ALL PASS)
- Test scripts (copy of project ones): /home/z/my-project/scripts/

## Continue in a follow-up message
Everything survives in this workspace. Ask for any of:
1. "Screenshots" — browser visual pass of all screens light+dark (needs ~2GB
   disk freed; the UI itself serves fine with `dx serve --platform web`)
2. "Push to GitHub <owner>/<repo>" — provide the repo URL + a fine-grained
   PAT (Contents: read/write); I'll push both commits.
3. Any screen change / new feature / bug — the codebase compiles clean on
   web + server targets and has 13 unit tests guarding the core logic.

## Run locally (2 commands)
cargo install dioxus-cli@0.7.11 --locked
RIDECIRCLE_ADMIN_EMAIL=admin@x.y RIDECIRCLE_ADMIN_PASSWORD=choose-one dx serve --platform web
→ http://localhost:8080 · admin at /admin
