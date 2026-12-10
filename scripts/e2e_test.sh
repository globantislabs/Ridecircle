#!/bin/bash
# RideCircle end-to-end API test against the live server on :8080.
# Exercises the real production paths: register → login → ride lifecycle →
# positions → pings → chat → SOS → admin control unit.
set -uo pipefail
BASE="http://localhost:8080"
PASS=0; FAIL=0
ok()   { PASS=$((PASS+1)); echo "  ✓ $1"; }
bad()  { FAIL=$((FAIL+1)); echo "  ✗ $1"; }
check() { # $1 desc, $2 haystack, $3 needle
  if echo "$2" | grep -q "$3"; then ok "$1"; else bad "$1 — got: ${2:0:180}"; fi
}

echo "── auth ──────────────────────────────────────────────"
TS=$(date +%s)
R1=$(curl -s -X POST $BASE/api/auth/register -H 'content-type: application/json' \
  -d "{\"email\":\"asha@$TS.test\",\"password\":\"Password#1\",\"name\":\"Asha Kulkarni\"}")
check "register rider 1" "$R1" '"token"'
T1=$(echo "$R1" | grep -oP '"token":"\K[a-f0-9]+')
R2=$(curl -s -X POST $BASE/api/auth/register -H 'content-type: application/json' \
  -d "{\"email\":\"vikram@$TS.test\",\"password\":\"Password#1\",\"name\":\"Vikram Rao\"}")
T2=$(echo "$R2" | grep -oP '"token":"\K[a-f0-9]+')
check "register rider 2" "$R2" '"token"'
DUP=$(curl -s -X POST $BASE/api/auth/register -H 'content-type: application/json' \
  -d "{\"email\":\"asha@$TS.test\",\"password\":\"Password#1\",\"name\":\"Dup\"}")
check "duplicate email rejected" "$DUP" 'already registered'
BAD=$(curl -s -X POST $BASE/api/auth/login -H 'content-type: application/json' \
  -d "{\"email\":\"asha@$TS.test\",\"password\":\"wrongpass1\"}")
check "wrong password rejected" "$BAD" 'Wrong email or password'
LOGIN=$(curl -s -X POST $BASE/api/auth/login -H 'content-type: application/json' \
  -d "{\"email\":\"asha@$TS.test\",\"password\":\"Password#1\"}")
check "login works" "$LOGIN" '"token"'
ME=$(curl -s "$BASE/api/auth/me?token=$T1")
check "me() resolves session" "$ME" 'Asha Kulkarni'

echo "── ride lifecycle ────────────────────────────────────"
STARTS_AT=$((TS + 86400))
NEW_RIDE=$(curl -s -X POST "$BASE/api/rides/create?token=$T1" -H 'content-type: application/json' \
  -d "{\"new\":{\"title\":\"Tamhini Ghat Sunday Run\",\"description\":\"Early start, breakfast at the top\",\"start_point\":\"Panvel toll\",\"starts_at\":$STARTS_AT,\"is_public\":true,\"waypoints\":[{\"name\":\"Panvel\",\"lat\":18.98,\"lng\":73.11},{\"name\":\"Kolad\",\"lat\":18.88,\"lng\":73.32},{\"name\":\"Mulshi\",\"lat\":18.62,\"lng\":73.48}]}}")
check "create ride" "$NEW_RIDE" '"invite_code"'
RIDE_ID=$(echo "$NEW_RIDE" | grep -oP '"id":\K[0-9]+' | head -1)
CODE=$(echo "$NEW_RIDE" | grep -oP '"invite_code":"\K[A-Z0-9]{6}')
echo "  (ride #$RIDE_ID, code $CODE)"
JOINED=$(curl -s -X POST "$BASE/api/rides/join?token=$T2&code=$CODE")
check "rider 2 joins by code" "$JOINED" "$CODE"
MEMBERS=$(curl -s "$BASE/api/rides/$RIDE_ID/members?token=$T1")
check "members list shows 2" "$MEMBERS" 'Vikram Rao'
START=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/start?token=$T1")
check "captain starts ride" "$START" '"active"'
NOTLEAD=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/end?token=$T2&cancel=false")
check "non-captain cannot end ride" "$NOTLEAD" 'Only the Captain'

echo "── live positions ────────────────────────────────────"
POS=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/position?token=$T2" -H 'content-type: application/json' \
  -d '{"report":{"lat":18.90,"lng":73.20,"speed_kmh":72.5,"heading_deg":83.0}}')
check "REST position fallback accepted (null = Ok)" "$POS" "null"
MINE=$(curl -s "$BASE/api/rides/$RIDE_ID/members?token=$T1")
check "position stored (72.5 km/h)" "$MINE" '"speed_kmh":72.5'

echo "── pings ─────────────────────────────────────────────"
PING=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/pings?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"fuel","lat":18.91,"lng":73.22,"note":"HP petrol bunk ahead"}')
check "drop fuel ping" "$PING" '"fuel"'
PING_ID=$(echo "$PING" | grep -oP '"id":\K[0-9]+')
APPROVED=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/pings/$PING_ID/status?token=$T1&status=approved")
check "captain approves ping as stop" "$APPROVED" '"approved"'
PING2=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/pings?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"regroup","lat":18.88,"lng":73.32,"note":"Kolad bridge regroup"}')
check "regroup ping" "$PING2" '"regroup"'

echo "── chat ──────────────────────────────────────────────"
CHAT=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/chat?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"text","body":"Roads are clear till Kolad"}')
check "send chat message" "$CHAT" 'Roads are clear'
HIST=$(curl -s "$BASE/api/rides/$RIDE_ID/chat?token=$T1")
check "chat history" "$HIST" 'joined the ride'
ANN=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/chat?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"announcement","body":"Rider 2 trying an announcement"}')
check "rider cannot announce" "$ANN" 'Captain or Co-Captain'
ANN2=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/chat?token=$T1" -H 'content-type: application/json' \
  -d '{"kind":"announcement","body":"Helmet check at the toll, leave in 10"}')
check "captain announces" "$ANN2" 'Helmet check'

echo "── sos ───────────────────────────────────────────────"
SOS=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/sos?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"breakdown","lat":18.90,"lng":73.21,"note":"Rear tyre puncture near KM 42"}')
check "raise breakdown SOS" "$SOS" '"open"'
SOS_ID=$(echo "$SOS" | grep -oP '"id":\K[0-9]+')
ACK=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/sos/$SOS_ID/ack?token=$T1")
check "captain acknowledges" "$ACK" '"acknowledged"'
RES=$(curl -s -X POST "$BASE/api/rides/$RIDE_ID/sos/$SOS_ID/resolve?token=$T1")
check "captain resolves" "$RES" '"resolved"'

echo "── clubs + garage ────────────────────────────────────"
CLUB=$(curl -s -X POST "$BASE/api/clubs/create?token=$T1" -H 'content-type: application/json' \
  -d '{"name":"Konkan Riders","city":"Mumbai","description":"Weekend ghat runs"}')
check "create club" "$CLUB" 'Konkan Riders'
CLUB_ID=$(echo "$CLUB" | grep -oP '"id":\K[0-9]+')
JOINC=$(curl -s -X POST "$BASE/api/clubs/$CLUB_ID/join?token=$T2")
check "join club (null = Ok)" "$JOINC" 'null'
BIKE=$(curl -s -X POST "$BASE/api/garage/bike?token=$T2" -H 'content-type: application/json' \
  -d '{"bike":{"model":"Royal Enfield Himalayan","reg":"MH12AB1234","odometer_km":14210.0}}')
check "save bike profile" "$BIKE" 'Himalayan'
MAINT=$(curl -s -X POST "$BASE/api/garage/maint?token=$T2" -H 'content-type: application/json' \
  -d '{"kind":"Oil change","note":"Motul 7100","odometer_km":14200.0}')
check "maintenance entry" "$MAINT" 'Oil change'

echo "── admin control unit ────────────────────────────────"
ALOGIN=$(curl -s -X POST $BASE/api/auth/login -H 'content-type: application/json' \
  -d "{\"email\":\"admin@ridecircle.app\",\"password\":\"Admin#2026Live\"}")
check "admin login (env-seeded)" "$ALOGIN" '"token"'
AT=$(echo "$ALOGIN" | grep -oP '"token":"\K[a-f0-9]+')
STATS=$(curl -s "$BASE/api/admin/stats?token=$AT")
check "admin stats" "$STATS" '"users"'
UCOUNT=$(echo "$STATS" | grep -oP '"users":\K[0-9]+'); if [ "${UCOUNT:-0}" -ge 3 ]; then ok "stats counts riders ($UCOUNT users)"; else bad "stats user count"; fi
MON=$(curl -s "$BASE/api/admin/rides?token=$AT")
check "ride monitor" "$MON" 'Tamhini Ghat'
SOSQ=$(curl -s "$BASE/api/admin/sos?token=$AT")
check "sos queue (resolved visible)" "$SOSQ" 'puncture'
DENY=$(curl -s "$BASE/api/admin/stats?token=$T1")
check "non-admin blocked" "$DENY" 'Admin access'
AEND=$(curl -s -X POST "$BASE/api/admin/rides/$RIDE_ID/end?token=$AT&cancel=false")
check "admin force-ends ride (null = Ok)" "$AEND" 'null'

echo "── websocket room ────────────────────────────────────"
python3 - <<PYEOF
import asyncio, json, sys
try:
    import websockets
except ImportError:
    print("  (websockets lib missing — skip WS test)")
    sys.exit(0)

async def main():
    import urllib.request
    # get a fresh token for rider1 via login
    req = urllib.request.Request("$BASE/api/auth/login", data=json.dumps({"email":"asha@$TS.test","password":"Password#1"}).encode(), headers={"content-type":"application/json"})
    tok = json.load(urllib.request.urlopen(req))["token"]
    ride_id = $RIDE_ID
    uri = f"ws://localhost:8080/api/ws/ride?ride_id={ride_id}&token={tok}"
    async with websockets.connect(uri) as ws:
        hello = json.loads(await asyncio.wait_for(ws.recv(), 10))
        assert hello.get("Hello") or "Hello" in hello, f"unexpected first frame: {str(hello)[:120]}"
        print("  ✓ WS Hello snapshot received (ride + members + pings)")
PYEOF
WSEXC=$?

echo "──────────────────────────────────────────────────────"
echo "PASS: $PASS  FAIL: $FAIL  (ws python exit: $WSEXC)"
[ $FAIL -eq 0 ] && echo "ALL E2E TESTS PASSED" || echo "SOME E2E TESTS FAILED"
