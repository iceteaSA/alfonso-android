"""Stub model for a day of work: an Anthropic Messages stream at the speed of a real model. It calls no real model.

The last mark `DAY-NAME key=value …` in a user message selects what the head does:
  DAY-STREAM secs=60 by=text|say     one long answer with a table, code, a path and links, at `rate` tokens a second (default 50)
  DAY-WORK steps=6 secs=10           tool calls, each after a short text of `secs` seconds, then an answer
  DAY-FILL steps=8                   a fast turn with that many tool calls, to make a long chat
  DAY-NOTE X                         `say` "Noted X"
  DAY-ASK style=plain|silence        a question for the person. `silence` gives a default and says that it can be undone
  DAY-OUTSIDE file=NAME              write a file outside the project: it makes a folder-access card
  DAY-FLOW                           install an automation that writes to a different agent: it makes an approval card
  DAY-BIG lines=3000                 a command with long output
  DAY-PICTURE                        read a PNG file, then answer with it as an attachment
  DAY-FAIL / DAY-OVERLOAD            respond with HTTP 400 / 529
requests.jsonl gets one short row for each request: who, step, bytes, the times of the first and the last token, the end.
"""
import http.server, json, os, pathlib, re, sys, threading, time

port, out = int(sys.argv[1]), pathlib.Path(sys.argv[2])
# A second stub in the same run needs new ids for its tool calls.
lock, count = threading.Lock(), [int(os.environ.get("FIRST", 0))]
PARAGRAPH = ("The build script reads the settings from the file and then starts the worker for each folder. "
             "I looked at the three places where the value is used, and only one of them checks the limit. "
             "This is the reason why the second run gives a different result on a computer with a slow disk. ")
CODE = '```rust\nfn limit(value: Option<u32>) -> u32 {\n    // The setting is optional, and zero means "no limit".\n    match value {\n        Some(0) | None => u32::MAX,\n        Some(n) => n,\n    }\n}\n```\n\n'
TABLE = "| File | Lines | State |\n|---|---|---|\n| `src/main.rs` | 212 | changed |\n| `src/limit.rs` | 48 | new |\n| `tests/limit.rs` | 96 | new |\n\n"


def markdown(tokens, tag):
    """About `tokens` tokens (4 characters each) in the form of a real answer."""
    head = f"## Result {tag}\n\nThe cause is in `src/limit.rs:42`. See [the guide](https://example.com/guide) and /sandbox/home/app/README.md.\n\n"
    body = [head]
    i = 0
    while sum(map(len, body)) < tokens * 4:
        i += 1
        body.append(f"### Step {i}\n\n{PARAGRAPH}{PARAGRAPH}\n\n- **First:** the limit is checked.\n- Second: the test runs `cargo test limit`.\n\n" + (CODE if i % 2 else TABLE))
    return "".join(body)[:tokens * 4] + f"\n\nEnd of {tag}."


def blocks(m):
    c = m.get("content") or []
    return [{"type": "text", "text": c}] if isinstance(c, str) else c


def text(b):
    c = b.get("content") if b.get("type") == "tool_result" else b.get("text", "")
    return c if isinstance(c, str) else "".join(x.get("text", "") for x in c or [] if isinstance(x, dict))


def plan(req):
    """-> (step, rate in tokens a second or None, blocks of the answer). A block is ("text", words) or (tool, arguments)."""
    if "say" not in {t.get("name") for t in req.get("tools") or []}:
        return "other", None, [("text", "Nothing to add.")]
    flat = [(b.get("type"), text(b)) for m in req["messages"] if m["role"] == "user" for b in blocks(m)]
    at = next((i for i in range(len(flat) - 1, -1, -1) if flat[i][0] == "text" and re.search(r"DAY-[A-Z]+", flat[i][1])), None)
    if at is None:
        return "hello", None, [("text", "Hello.")]
    mark = re.findall(r"DAY-([A-Z]+)([^\n]*)", flat[at][1])[-1]
    step, words = mark[0], mark[1].split()
    arg = dict(w.split("=", 1) for w in words if "=" in w)
    after = flat[at + 1:]
    results = [t for k, t in after if k == "tool_result"]
    last = max([i for i, (k, _) in enumerate(after) if k == "tool_result"], default=-1)
    news = "\n".join(t for k, t in after[last + 1:] if k == "text")
    rate = float(arg.get("rate", 50))
    n = len(results)
    if step == "STREAM":
        answer = markdown(int(float(arg.get("secs", 60)) * rate), arg.get("tag", "one"))
        if n == 0: return step, rate, [("say", {"text": answer})] if arg.get("by") == "say" else [("text", answer)]
    if step == "BREAK" and n == 0: return step, rate, [("text", "TRY. " + markdown(int(6 * rate), arg.get("tag", "break")))]
    if step == "WORK":
        steps, secs = int(arg.get("steps", 6)), float(arg.get("secs", 10))
        if n < steps:
            thought = (PARAGRAPH * 40)[:int(secs * rate) * 4]
            tool = [("read", {"path": "README.md"}), ("grep", {"pattern": "Test", "path": "."}), ("bash", {"command": f"sleep 1; echo step {n + 1}; ls -la", "description": "Listing the files"})][n % 3]
            return step, rate, [("text", thought), tool]
        if n == steps: return step, rate, [("say", {"text": markdown(int(secs * rate), arg.get("tag", "work"))})]
    if step == "FILL":
        steps = int(arg.get("steps", 8))
        if n < steps:
            return step, None, [("text", PARAGRAPH), [("read", {"path": "README.md"}), ("bash", {"command": f"echo {arg.get('tag')} line {n}; head -c 600 /usr/share/dbus-1/session.conf", "description": "Reading a part"})][n % 2]]
        if n == steps: return step, None, [("say", {"text": markdown(180, arg.get("tag", "fill"))})]
    if step == "NOTE" and n == 0: return step, None, [("say", {"text": "Noted " + words[0]})]
    if step == "ASK":
        if n == 0:
            more = {"default_decision": "Use green", "why_it_matters": "It is only a color.", "scope": "One page", "reversibility": 1.0} if arg.get("style") == "silence" else {}
            return step, None, [("ask", {"question": "Which color should the page's title have?", "options": ["Use blue", "Use green"], **more})]
        if n == 1 and news.strip(): return step, None, [("say", {"text": "After my question I got: " + news.strip()[-600:]})]
    if step == "OUTSIDE":
        if n == 0:
            folder = pathlib.Path(os.environ.get("DAY_OUTSIDE_DIR", "/sandbox/home/private"))
            name = arg.get("file", "x")
            if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", name):
                raise ValueError("expected a plain test filename")
            return step, None, [("write", {"path": str(folder / name), "content": "ran"})]
        if n == 1: return step, None, [("say", {"text": "The tool says: " + results[-1][:700]})]
        return step, None, [("text", "sent")]
    if step == "FLOW":
        # The install reads its files over the agent's own AFT route, and only a tool call opens that.
        if n == 0: return step, None, [("read", {"path": "automation/manifest.json"})]
        if n == 1: return step, None, [("flow", {"action": "install", "script_path": "automation/flow.js", "manifest_path": "automation/manifest.json"})]
        if n == 2: return step, None, [("say", {"text": "The flow tool says: " + results[-1][:900]})]
        return step, None, [("say", {"text": "Later I got: " + news.strip()[-600:]})] if n == 3 and news.strip() else [("text", "sent")]
    if step == "BIG":
        if n == 0: return step, None, [("bash", {"command": f"seq 1 {arg.get('lines', 3000)} | sed 's/$/ a line of a long build log with some words in it/'", "description": "Building"})]
        if n == 1: return step, None, [("say", {"text": f"The output had {len(results[0])} characters."})]
    if step == "COMMAND":
        if n == 0: return step, None, [("bash", {"command": "printf 'command-start\\n'; sleep 12; printf 'command-end\\n'", "description": "Print two lines"})]
        return step, None, [("say", {"text": "Command finished: " + results[-1]})]
    if step == "PICTURE":
        if n == 0: return step, None, [("read", {"path": "picture.png"})]
        if n == 1: return step, None, [("say", {"text": "Here is the picture: ![the chart](picture.png)", "media": [{"path": "picture.png"}]})]
    return step, None, [("text", "sent")]


tries = {}


class Broken(Exception):
    pass


class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def reply(self, body, kind="application/json"):
        self.send_response(200); self.send_header("content-type", kind); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)

    def do_GET(self):
        self.reply(b'{"data":[],"has_more":false}')

    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length", 0)))
        req = json.loads(raw or b"{}")
        if "count_tokens" in self.path:
            return self.reply(json.dumps({"input_tokens": len(raw) // 4}).encode())
        step, rate, answer = plan(req)
        who = re.search(r"You are (\w+),", json.dumps(req.get("system") or ""))
        with lock:
            count[0] += 1; n = count[0]
        breaks = False
        if step == "BREAK" and answer[0][1].startswith("TRY."):
            # The first try ends in the middle, as with a provider that fails. The later tries are complete.
            with lock: tries[who and who[1]] = own = tries.get(who and who[1], 0) + 1
            breaks = own == 1; answer = [("text", answer[0][1].replace("TRY.", "Discarded words." if breaks else "Final words.", 1))]
        row = {"n": n, "t": time.time(), "who": who and who[1], "step": step, "bytes": len(raw), "messages": len(req.get("messages") or []), "pictures": [(b["source"].get("media_type"), len(b["source"].get("data") or "")) for m in req.get("messages") or [] for b in blocks(m) if b.get("type") == "image" and isinstance(b.get("source"), dict)],
               "tail": [[m["role"], [text(b)[:300] or b.get("type") for b in blocks(m)]] for m in (req.get("messages") or [])[-3:]], "answer": [[k, v if isinstance(v, str) and len(v) < 900 else json.dumps(v)[:900]] for k, v in answer], "first": None}
        status = {"FAIL": 400, "OVERLOAD": 529}.get(step)
        if status:
            kind = "invalid_request_error" if status == 400 else "overloaded_error"
            body = json.dumps({"type": "error", "error": {"type": kind, "message": f"Sandbox provider returned HTTP {status}"}}).encode()
            row.update(http=status, end="provider error", last=time.time())
            with lock, open(out / "requests.jsonl", "a") as f:
                f.write(json.dumps(row) + "\n")
            self.send_response(status)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        # The size that the model reports decides when the history is folded, so it is the true one.
        use = {"input_tokens": len(raw) // 4, "output_tokens": 1}
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.send_header("connection", "close"); self.end_headers(); self.close_connection = True

        def send(e):
            self.wfile.write(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n".encode()); self.wfile.flush()

        try:
            send({"type": "message_start", "message": {"id": f"msg_stub_{n}", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": use}})
            sent, total, began = 0, 0, time.time()
            for i, (kind, value) in enumerate(answer):
                words = value if kind == "text" else json.dumps(value)
                send({"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""} if kind == "text" else {"type": "tool_use", "id": f"toolu_day_{n}_{i}", "name": kind, "input": {}}})
                # A real model sends a few tokens in each event.
                size = 12 if rate else len(words) or 1
                for at in range(0, len(words), size):
                    part = words[at:at + size]
                    send({"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": part} if kind == "text" else {"type": "input_json_delta", "partial_json": part}})
                    row["first"] = row["first"] or time.time(); sent += len(part)
                    if breaks and at > len(words) // 2: raise Broken
                    if rate:
                        wait = began + sent / 4 / rate - time.time()
                        if wait > 0: time.sleep(wait)
                send({"type": "content_block_stop", "index": i})
            send({"type": "message_delta", "delta": {"stop_reason": "end_turn" if answer[-1][0] == "text" else "tool_use", "stop_sequence": None}, "usage": {"output_tokens": max(sent // 4, 1)}})
            send({"type": "message_stop"}); row["end"] = "complete"
        except Broken:
            row["end"] = "broken by the stub"
        except OSError:
            row["end"] = "closed by the client"
        row["last"] = time.time()
        with lock, open(out / "requests.jsonl", "a") as f:
            f.write(json.dumps(row) + "\n")


class Server(http.server.ThreadingHTTPServer):
    daemon_threads, request_queue_size = True, 128


Server(("127.0.0.1", port), H).serve_forever()
