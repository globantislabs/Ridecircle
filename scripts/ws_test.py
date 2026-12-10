import asyncio, json, urllib.request, sys

BASE = "http://localhost:8080"
def login(email, pw):
    req = urllib.request.Request(BASE + "/api/auth/login", data=json.dumps({"email": email, "password": pw}).encode(), headers={"content-type": "application/json"})
    return json.load(urllib.request.urlopen(req))["token"]

import time
TS = str(int(time.time()))
r1 = json.load(urllib.request.urlopen(urllib.request.Request(BASE + "/api/auth/register", data=json.dumps({"email": f"ws1_{TS}@t.test", "password": "Password#1", "name": "WS Rider One"}).encode(), headers={"content-type": "application/json"})))
r2 = json.load(urllib.request.urlopen(urllib.request.Request(BASE + "/api/auth/register", data=json.dumps({"email": f"ws2_{TS}@t.test", "password": "Password#1", "name": "WS Rider Two"}).encode(), headers={"content-type": "application/json"})))
t1, t2 = r1["token"], r2["token"]
now = int(time.time()) + 7200
ride = json.load(urllib.request.urlopen(urllib.request.Request(f"{BASE}/api/rides/create?token={t1}", data=json.dumps({"new": {"title": "WS Live Test", "description": "", "start_point": "Test", "starts_at": now, "is_public": True, "waypoints": [{"name": "A", "lat": 19.0, "lng": 73.0}, {"name": "B", "lat": 18.8, "lng": 73.3}]}}).encode(), headers={"content-type": "application/json"})))
rid = ride["id"]
code = ride["invite_code"]
urllib.request.urlopen(urllib.request.Request(f"{BASE}/api/rides/join?token={t2}&code={code}", data=b"{}", headers={"content-type": "application/json"}))
urllib.request.urlopen(urllib.request.Request(f"{BASE}/api/rides/{rid}/start?token={t1}", data=b"{}", headers={"content-type": "application/json"}))

import websockets

async def main():
    uri1 = f"ws://localhost:8080/api/ws/ride?ride_id={rid}&token={t1}"
    uri2 = f"ws://localhost:8080/api/ws/ride?ride_id={rid}&token={t2}"
    async with websockets.connect(uri1) as ws1, websockets.connect(uri2) as ws2:
        # both get Hello snapshots
        h1 = json.loads(await asyncio.wait_for(ws1.recv(), 10))
        h2 = json.loads(await asyncio.wait_for(ws2.recv(), 10))
        assert "Hello" in h1 and "Hello" in h2, f"bad hello: {list(h1.keys())}"
        members = h1["Hello"]["members"]
        print(f"  ok Hello snapshots (members={len(members)})")

        # rider2 posts a position over the socket; BOTH sockets must receive Positions
        await ws2.send(json.dumps({"Position": {"lat": 18.9123, "lng": 73.2245, "speed_kmh": 68.0, "heading_deg": 91.0}}))
        got1 = json.loads(await asyncio.wait_for(ws1.recv(), 10))
        got2 = json.loads(await asyncio.wait_for(ws2.recv(), 10))
        assert "Positions" in got1 and "Positions" in got2, f"expected Positions: {list(got1.keys())}"
        rider = [m for m in got1["Positions"] if m["name"] == "WS Rider Two"][0]
        assert abs(rider["lat"] - 18.9123) < 1e-9 and abs(rider["speed_kmh"] - 68.0) < 0.01, f"bad pos: {rider}"
        print(f"  ok live Positions broadcast to both riders ({rider['speed_kmh']} km/h)")

        # rider2 sends chat over the socket; rider1 receives it
        await ws2.send(json.dumps({"Chat": {"body": "Copy that, holding formation"}}))
        msg = json.loads(await asyncio.wait_for(ws1.recv(), 10))
        assert "Chat" in msg and "formation" in msg["Chat"]["body"], f"bad chat: {str(msg)[:120]}"
        print(f"  ok live chat relay: '{msg['Chat']['body']}'")

        # REST fallback position while sockets open → still broadcast
        urllib.request.urlopen(urllib.request.Request(f"{BASE}/api/rides/{rid}/position?token={t2}", data=json.dumps({"report": {"lat": 18.87, "lng": 73.29, "speed_kmh": 74.0, "heading_deg": 88.0}}).encode(), headers={"content-type": "application/json"}))
        upd = json.loads(await asyncio.wait_for(ws1.recv(), 10))
        assert "Positions" in upd, f"expected Positions after REST fallback: {list(upd.keys())}"
        print("  ok REST position fallback broadcasts to WS room")

        print("WS ROOM: ALL PASS")

asyncio.run(main())
