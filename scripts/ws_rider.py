import asyncio, json, sys

BASE, RIDE_ID, COOKIE = sys.argv[1], int(sys.argv[2]), sys.argv[3]

async def main():
    import websockets
    ws_url = BASE.replace("http", "ws") + f"/api/ride_ws?ride_id={RIDE_ID}"
    async with websockets.connect(ws_url, additional_headers={"Cookie": COOKIE}, max_size=None) as ws:
        snap = json.loads(await asyncio.wait_for(ws.recv(), 10))
        print("joined:", snap["type"], len(snap["members"]), "members")
        # Second rider (Rider Raj, user 2) shares positions around Mumbai
        points = [(19.10, 72.88), (19.08, 72.87), (19.05, 72.86), (19.03, 72.85)]
        for lat, lng in points:
            await ws.send(json.dumps({"type": "position", "lat": lat, "lng": lng}))
            await asyncio.sleep(3.2)
        await ws.send(json.dumps({"type": "ping", "kind": "fuel"}))
        await ws.send(json.dumps({"type": "chat", "body": "Fuel stop in 5 km, follow me"}))
        # stay connected a while so the room shows 2 online
        await asyncio.sleep(25)

asyncio.run(main())
