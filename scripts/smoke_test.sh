#!/usr/bin/env bash
# Runtime smoke test for the RideCircle server API.
# Requires the server to be listening on http://127.0.0.1:8080
set -uo pipefail

BASE="http://127.0.0.1:8080"
PASS=0
FAIL=0

check() {
  local name="$1" expected="$2" actual="$3"
  if [ "$expected" = "$actual" ]; then
    PASS=$((PASS + 1)); echo "PASS  $name"
  else
    FAIL=$((FAIL + 1)); echo "FAIL  $name (expected $expected, got $actual)"
  fi
}

jqget() { python3 -c "import sys, json; d = json.load(sys.stdin); print(d$1)"; }

# --- register two users (first user becomes admin) ---
r1=$(curl -s -o /dev/null -w "%{http_code}" -D /tmp/h1.txt -X POST "$BASE/api/auth/register" \
  -H 'Content-Type: application/json' \
  -d '{"form":{"email":"captain@ridecircle.app","display_name":"Captain Rita","password":"helmet1234"}}')
check "register captain" "200" "$r1"
CAP_COOKIE=$(grep -i '^set-cookie' /tmp/h1.txt | grep -o 'rc_session=[^;]*' | head -1)

r2=$(curl -s -o /dev/null -w "%{http_code}" -D /tmp/h2.txt -X POST "$BASE/api/auth/register" \
  -H 'Content-Type: application/json' \
  -d '{"form":{"email":"rider@ridecircle.app","display_name":"Rider Raj","password":"helmet1234"}}')
check "register rider" "200" "$r2"
RIDER_COOKIE=$(grep -i '^set-cookie' /tmp/h2.txt | grep -o 'rc_session=[^;]*' | head -1)

# --- me ---
me=$(curl -s "$BASE/api/auth/me" -H "Cookie: $CAP_COOKIE" | jqget "['role']")
check "first user is admin" "admin" "$me"
me2=$(curl -s "$BASE/api/auth/me" -H "Cookie: $RIDER_COOKIE" | jqget "['role']")
check "second user is rider" "rider" "$me2"

# --- unauthorized access is rejected ---
anon=$(curl -s -o /dev/null -w "%{http_code}" "$BASE/api/auth/me")
check "anon /me rejected" "401" "$anon"

# --- create a ride (captain) ---
ride_json=$(curl -s -X POST "$BASE/api/rides" -H "Cookie: $CAP_COOKIE" -H 'Content-Type: application/json' \
  -d '{"form":{"title":"Sunrise Coast Run","description":"Coastal highway loop","starts_at":"2026-12-20T05:30:00Z","is_public":true,"stops":[{"name":"Start plaza","lat":19.0760,"lng":72.8777},{"name":"Tea break","lat":18.9367,"lng":72.8321},{"name":"Lighthouse","lat":18.8976,"lng":72.8041}]}}')
ride_id=$(echo "$ride_json" | jqget "['id']")
invite=$(echo "$ride_json" | jqget "['invite_code']")
dist=$(echo "$ride_json" | jqget "['distance_km']")
status=$(echo "$ride_json" | jqget "['status']")
echo "    ride id=$ride_id invite=$invite distance=${dist}km status=$status"
check "ride created with id" "1" "$ride_id"
if python3 -c "import sys; sys.exit(0 if 5.0 < float('$dist') < 60.0 else 1)"; then
  PASS=$((PASS + 1)); echo "PASS  distance computed (${dist}km)"
else
  FAIL=$((FAIL + 1)); echo "FAIL  distance computed (${dist}km)"
fi

# --- rider joins by invite code ---
j=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/api/rides/join" -H "Cookie: $RIDER_COOKIE" \
  -H 'Content-Type: application/json' -d "{\"form\":{\"code\":\"$invite\"}}")
check "rider joins by code" "200" "$j"

# --- member list shows both ---
members=$(curl -s "$BASE/api/rides/$ride_id" -H "Cookie: $CAP_COOKIE" | python3 -c "import sys,json; d=json.load(sys.stdin); print(len(d['members']))")
check "ride has 2 members" "2" "$members"

# --- rider raises SOS; captain resolves ---
sos=$(curl -s -X POST "$BASE/api/rides/$ride_id/sos" -H "Cookie: $RIDER_COOKIE" -H 'Content-Type: application/json' \
  -d '{"form":{"note":"Tyre pressure low","lat":18.93,"lng":72.83}}')
sos_id=$(echo "$sos" | jqget "['id']")
check "sos raised" "1" "$sos_id"
res=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/api/sos/$sos_id/resolve" -H "Cookie: $CAP_COOKIE")
check "captain resolves sos" "200" "$res"

# --- admin endpoints gated ---
anon_admin=$(curl -s -o /dev/null -w "%{http_code}" "$BASE/api/admin/stats")
check "anon admin blocked" "401" "$anon_admin"
rider_admin=$(curl -s -o /dev/null -w "%{http_code}" "$BASE/api/admin/stats" -H "Cookie: $RIDER_COOKIE")
check "rider admin blocked" "403" "$rider_admin"
admin_ok=$(curl -s "$BASE/api/admin/stats" -H "Cookie: $CAP_COOKIE" | jqget "['users']")
check "admin sees stats" "2" "$admin_ok"

# --- lifecycle: schedule then live ---
s1=$(curl -s -X POST "$BASE/api/rides/$ride_id/status" -H "Cookie: $CAP_COOKIE" -H 'Content-Type: application/json' -d '{"form":{"status":"scheduled"}}' | jqget "['status']")
check "status scheduled" "scheduled" "$s1"
s2=$(curl -s -X POST "$BASE/api/rides/$ride_id/status" -H "Cookie: $CAP_COOKIE" -H 'Content-Type: application/json' -d '{"form":{"status":"live"}}' | jqget "['status']")
check "status live" "live" "$s2"
s3=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE/api/rides/$ride_id/status" -H "Cookie: $CAP_COOKIE" -H 'Content-Type: application/json' -d '{"form":{"status":"planning"}}')
check "invalid transition blocked" "409" "$s3"

# --- clubs + garage ---
club=$(curl -s -X POST "$BASE/api/clubs/new" -H "Cookie: $RIDER_COOKIE" -H 'Content-Type: application/json' \
  -d '{"form":{"name":"Konkan Riders","description":"Weekend coastal rides"}}')
club_name=$(echo "$club" | jqget "['name']")
check "club created" "Konkan Riders" "$club_name"
clubs_after=$(curl -s "$BASE/api/clubs" -H "Cookie: $RIDER_COOKIE" | python3 -c "import sys,json; print(len(json.load(sys.stdin)))")
check "club listed" "1" "$clubs_after"
garage=$(curl -s -X PUT "$BASE/api/garage/bike" -H "Cookie: $RIDER_COOKIE" -H 'Content-Type: application/json' \
  -d '{"bike":{"user_id":0,"nickname":"Blackbird","make_model":"RE Himalayan 450","odometer_km":12345,"plate":"MH12 AB 1234"}}' | jqget "['nickname']")
check "bike saved" "Blackbird" "$garage"

# --- websocket room (python) ---
python3 - "$BASE" "$ride_id" "$CAP_COOKIE" "$RIDER_COOKIE" <<'PY'
import asyncio, json, sys, urllib.request

base, ride_id, cap_cookie, rider_cookie = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]

async def main():
    try:
        import websockets
    except ImportError:
        print("SKIP  websocket test (websockets not installed)")
        return

    async def connect(cookie):
        ws_url = base.replace("http", "ws") + f"/api/ride_ws?ride_id={ride_id}"
        headers = {"Cookie": cookie}
        return await websockets.connect(ws_url, additional_headers=headers, max_size=None)

    async with await connect(cap_cookie) as cap, await connect(rider_cookie) as rider:
        # Captain gets RoomState snapshot
        snap = json.loads(await asyncio.wait_for(cap.recv(), 10))
        assert snap["type"] == "room_state", snap
        assert len(snap["members"]) == 2, snap

        # Rider receives the snapshot too, then joins with a position
        snap2 = json.loads(await asyncio.wait_for(rider.recv(), 10))
        assert snap2["type"] == "room_state", snap2

        await rider.send(json.dumps({"type": "position", "lat": 18.95, "lng": 72.83}))
        got = json.loads(await asyncio.wait_for(cap.recv(), 10))
        assert got["type"] == "position" and got["rider_id"] != snap["members"][0]["user_id"], got

        async def recv_until(ws, want_type, timeout=10):
            # The sender also receives their own broadcasts; skip until wanted.
            while True:
                got = json.loads(await asyncio.wait_for(ws.recv(), timeout))
                if got.get("type") == want_type:
                    return got

        # Ping broadcast
        await cap.send(json.dumps({"type": "ping", "kind": "fuel"}))
        got = await recv_until(rider, "ping")
        assert got["kind"] == "fuel", got

        # Chat broadcast
        await rider.send(json.dumps({"type": "chat", "body": "Water break at the toll"}))
        got = await recv_until(cap, "chat")
        assert "toll" in got["msg"]["body"], got

        # SOS broadcast
        await cap.send(json.dumps({"type": "sos", "note": "Need help at km 42"}))
        got = await recv_until(rider, "sos")
        assert "km 42" in got["alert"]["note"], got

        print("PASS  websocket room (snapshot/position/ping/chat/sos)")

asyncio.run(main())
PY

echo
echo "results: $PASS passed, $FAIL failed"
exit $((FAIL > 0 ? 1 : 0))
