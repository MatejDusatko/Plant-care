"""Plant monitor local server. Run with python3 server.py."""
import json
import sqlite3
from pathlib import Path
from datetime import datetime, timezone
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from functools import partial

ROOT = Path(__file__).resolve().parent
DB = ROOT / "plant.sqlite3"

def assess(s):
    messages = []
    if s["moisture"] < 30:
        messages.append("Zalij rostlinu")
    if s["light"] < 500:
        messages.append("Přesuň rostlinu na světlejší místo")
    if s["temperature"] > 30:
        messages.append("Rostlině je příliš horko")
    if s["temperature"] < 15:
        messages.append("Rostlině je příliš chladno")
    return messages or ["Rostlina je v pořádku"]

def connect():
    db = sqlite3.connect(DB)
    db.execute("CREATE TABLE IF NOT EXISTS readings (id INTEGER PRIMARY KEY, payload TEXT NOT NULL)")
    return db

def validate(data):
    limits = {"moisture": (0,100), "temperature": (-40,80), "humidity": (0,100), "light": (0,200000)}
    result = {}
    for key, (low, high) in limits.items():
        v = data[key]
        if type(v) not in (int,float) or not low <= v <= high:
            raise ValueError(key)
        result[key] = v
    result["time"] = datetime.now(timezone.utc).isoformat()
    result["source"] = "sensor"
    return result

class Handler(SimpleHTTPRequestHandler):
    def reply(self, obj, status=200):
        body = json.dumps(obj, ensure_ascii=False).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/api/readings":
            with connect() as db:
                rows = db.execute("SELECT payload FROM readings ORDER BY id DESC LIMIT 100").fetchall()
            self.reply([json.loads(r[0]) for r in rows])
        else:
            super().do_GET()

    def do_POST(self):
        if self.path != "/api/readings":
            return self.reply({"error":"Not found"}, 404)
        try:
            n = int(self.headers.get("Content-Length", "0"))
            if not 0 < n <= 2048:
                raise ValueError()
            s = validate(json.loads(self.rfile.read(n)))
            with connect() as db:
                db.execute("INSERT INTO readings(payload) VALUES (?)", (json.dumps(s),))
            self.reply({"ok": True, "advice": assess(s)}, 201)
        except (ValueError, KeyError, TypeError):
            self.reply({"error":"Invalid reading"}, 400)

if __name__ == "__main__":
    print("Otevři http://localhost:8000", flush=True)
    ThreadingHTTPServer(("0.0.0.0",8000), partial(Handler, directory=str(ROOT / "web"))).serve_forever()
