# Writing a connector

A connector is a small program of your own that tells EDM where a link's file
is. EDM gives it the link, it answers with the file's address, and EDM does
the rest: the name, the folder, resuming, checks and speed limits.

Connectors are added and switched on in **Options › Connectors**. There are
none on a phone. What each button there does is in
[Options › Connectors](guide/options-connectors.md).

**A connector is not sandboxed.** It runs as a program of yours and can read,
change and send whatever you can. Switch on only what you wrote or whose maker
you trust.

## A connector anyone can write

You need one small script's worth of Python, and Python 3 on the computer. Say
`example.com/item/7` is a page, and its file is `files.example.com/7.zip`.

1. In **Options › Connectors** press **New connector…**, give a name and the
   site, and press **Create**. EDM makes a folder with two files and opens it.
2. `manifest.json` says which links it takes:

   ```json
   { "name": "My site", "entrypoint": "connector.py", "matchers": { "domains": ["example.com"] } }
   ```

3. `connector.py` finds the file. Change its last two lines to suit your site:

   ```python
   import json, sys
   ask = json.loads(sys.stdin.readline())
   number = ask["url"].rstrip("/").rsplit("/", 1)[1]
   print(json.dumps({"targets": [{"url": f"https://files.example.com/{number}.zip"}]}))
   ```

4. Press **Try it…**, paste a link and see what it answered, or what is wrong.
   Nothing is downloaded. Change the script and try again: EDM need not be
   started again.
5. Turn on its switch. From now on a link of that site goes to it first.

That is all of it. The script reads one line of JSON and prints one line of
JSON. It is started for each link and ends after it.

### What it may print

One JSON object to a line. It may print as many `said` lines as it likes, then
one of the others, which ends it.

| A line | What EDM does |
|---|---|
| `{"said": "Waiting for the site"}` | Shows the words on the download |
| `{"targets": [{"url": "https://…"}]}` | Downloads it. With more than one, each becomes a download of its own |
| `{"choices": [{"id": "hd", "label": "HD, 1.2 GB"}]}` | Lets the person choose in Add URL, then asks again with `"quality": "hd"`. With nobody there to choose, the first is taken |
| `{"error": "Sign in first"}` | Stops the download and shows the words on it |

In Python, write `print(…, flush=True)` for `said`, or the words come only at
the end. Anything for yourself goes to standard error (`file=sys.stderr`): **Show
log** opens it.

### What it is given

```text
{"url": "https://example.com/item/7", "settings": {}, "quality": "hd"}
```

`settings` holds what the person filled in (below). `quality` is there only
after a choice.

### A target

| Field | |
|---|---|
| `url` | The file's address: `http`, `https` or `ftp`. Anything else is refused, and so is an address inside the home network (`192.168.…`, `localhost`) for a web link that is out on the internet |
| `filename` | What to call it. Left out, EDM finds the name itself |
| `headers` | Sent with the request, as `{"Referer": "https://example.com/"}` |
| `audio_track_url` | The sound's address, where a video has it apart; EDM joins the two |
| `size` | In bytes, where you know it |

There may be up to 5,000 targets. They are asked for again when a download is
started again, so **give the same files in the same order each time**.

## The manifest, field by field

Only `name`, `entrypoint` and one list in `matchers` have to be there; one that
wants `finished` may leave `matchers` out. This one is for a service that needs a key:

```json
{
  "manifest": 1,
  "id": "community.torbox",
  "name": "TorBox",
  "version": "1.0.0",
  "description": "Magnets through your TorBox account",
  "author": "You",
  "entrypoint": "torbox.py",
  "modes": ["resolve"],
  "max_inflight": 1,
  "matchers": { "schemes": ["magnet"], "extensions": [], "domains": [], "priority": 50 },
  "wants": [],
  "settings_schema": [
    { "key": "api_key", "type": "secret", "label": "API key", "description": "From TorBox › Settings" }
  ]
}
```

| Field | Left out | |
|---|---|---|
| `manifest` | 1 | The kind of manifest. There is only 1 |
| `id` | the folder's name | 3 to 64 of `a-z`, `0-9`, `-` and `.`, with a `.` inside. It has to be the folder's name, and may not begin with `edm.` |
| `name` | needed | The name people see |
| `version`, `description`, `author` | `"1"`, and nothing | In your own words |
| `entrypoint` | needed | The program, a file in the folder. Where Windows needs another: `{"windows": "tool.exe", "other": "tool"}` |
| `matchers` | needed | Which links it takes, below |
| `settings_schema` | nothing | What a person can set, below |
| `stays` | `false` | `true` for [a program that stays](#a-program-that-stays) |
| `max_inflight` | 1 | How many links it is asked about at once |
| `modes` | `["resolve"]` | Leave it out: it is the only one that works yet |
| `wants` | nothing | `["cookies"]` asks for the site's cookies. They are sent only once the person allows it under **Configure**, in Options › Connectors. `["finished"]` asks to be [told of finished downloads](#told-of-finished-downloads), in the same way |

A `.py` file is started with Python 3 and a `.js` file with Node.js. EDM brings
neither. Any other file is started itself, so on macOS and Linux it has to be
executable.

### Which links it takes

| In `matchers` | Takes |
|---|---|
| `"domains": ["example.com"]` | That site and what is under it, as `www.example.com`; not `badexample.com` |
| `"schemes": ["magnet"]` | Links that begin with `magnet:` |
| `"extensions": ["torrent"]` | Links whose path ends in `.torrent` |
| `"priority": 50` | Of two that take a link, the higher is asked. The order a person sets with **Move up** and **Move down** comes first |

One that fits is enough.

### What a person can set

**Configure** makes a form out of `settings_schema`. Each setting has a `key`,
under which your program finds it in `settings`, a `type` and a `label`; it may
have a `description` and a `default`.

| `type` | |
|---|---|
| `bool` | A check box |
| `string` | A text |
| `int` | A whole number; `min` and `max` may bound it |
| `select` | One of `options`: `[{"value": "a", "label": "The first"}]` |
| `secret` | A password or key. Kept in the system's own store for passwords, shown as `•••` in the log, and never with a `default` |

One that is not filled in and has no default is missing from `settings`, so look
before you use it and say what is needed.

## Told of finished downloads

With `"wants": ["finished"]` in its manifest, and once the person allows it
under **Configure**, a connector is told of every download that finishes,
whichever connector or site it came from: to sort it, copy it to a server or
tell your phone. It may leave `matchers` out if it does nothing else.

It is started for each one, and reads this line in place of a link's:

```text
{"finished": {"name": "a.zip", "path": "/home/me/Downloads/a.zip", "size": 7, "url": "https://example.com/a.zip"}, "settings": {}}
```

`size` is in bytes, or `null` where it is not known; a name and password in the
link are left out. No answer is needed. `{"error": "The server is off"}` is shown
over the list, and the download stays finished. A `said` at least every two
minutes says it is still at work.

A connector that also takes links looks which of the two it was given:

```python
asked = json.loads(sys.stdin.readline())
if "finished" in asked:
    file = asked["finished"]
```

## Where things are

EDM's own folder is `~/Library/Application Support/edm-engine` on macOS,
`~/.local/share/edm-engine` on Linux and `%LOCALAPPDATA%\edm-engine` on Windows;
`edm-data` beside a portable EDM.

| In it | |
|---|---|
| `connectors/<id>/` | Your connector. A folder made by hand is found too, when Options › Connectors is opened |
| `connectors/<id>.log` | What it wrote to standard error |
| `connector-data/<id>/` | Where it is started, and where it may keep things. **Remove…** deletes it too |

To give a connector to someone, give them its folder. If you pack it to send
it, they unpack it first. They add it with **Add from a folder…**, and it
starts off.

## When it goes wrong

A connector that fails, hangs or prints nonsense fails that one link and nothing
else. These are EDM's words for it:

| On the download, or in **Try it…** | |
|---|---|
| "My site stopped without an answer" | It ended with no `targets`, `choices` or `error`. A Python error is in the log |
| "My site did not answer" | Two minutes with no line. Print a `said` now and then while you wait |
| "My site wrote a line that is not JSON" | Often a `print` meant for yourself: send it to standard error |
| "My site wrote a line EDM does not understand: …" | JSON, but none of the lines above |
| "My site needs Python 3, which is not on this computer" | Install it |
| "My site keeps failing, so it is not started any more" | Three failures within a minute. Switch it off and on |

## A service with a key: TorBox

An example to read. EDM does not come with it, and the service's paths and field
names here only show the idea: look them up before you use it. Its manifest is
the one above, in a folder called `community.torbox`; this is its `torbox.py`.

```python
import json, sys, time, urllib.parse, urllib.request, uuid

API = "https://api.torbox.app/v1/api/torrents"
asked = json.loads(sys.stdin.readline())
key = asked["settings"].get("api_key")
if not key:
    print(json.dumps({"error": "TorBox needs your API key: Options › Connectors › Configure"}))
    sys.exit()

def ask(path, form=None):
    headers, body = {"Authorization": f"Bearer {key}"}, None
    if form:
        mark = uuid.uuid4().hex
        parts = [f'--{mark}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n' for k, v in form.items()]
        body = ("".join(parts) + f"--{mark}--\r\n").encode()
        headers["Content-Type"] = f"multipart/form-data; boundary={mark}"
    with urllib.request.urlopen(urllib.request.Request(f"{API}/{path}", body, headers), timeout=30) as r:
        return json.load(r)["data"]

torrent = ask("createtorrent", {"magnet": asked["url"]})["torrent_id"]
while True:
    found = ask(f"mylist?id={torrent}")
    if found.get("download_finished"):
        break
    print(json.dumps({"said": "TorBox is fetching it"}), flush=True)
    time.sleep(5)

def link(file):
    query = urllib.parse.urlencode({"token": key, "torrent_id": torrent, "file_id": file["id"]})
    return {"url": ask(f"requestdl?{query}"), "filename": file["short_name"]}

print(json.dumps({"targets": [link(f) for f in found["files"]]}))
```

## A program that stays

Most connectors do not need this. Where starting is slow, or a sign-in should be
kept between links, put `"stays": true` in the manifest: EDM starts the program
once and asks it about one link after another.

The lines are then [JSON-RPC 2.0](https://www.jsonrpc.org/specification), one
message to a line, in UTF-8, at most 8 MiB. What EDM asks has an `id`, and the
answer carries the same one.

```python
import json, sys

def send(message):
    print(json.dumps({"jsonrpc": "2.0", **message}), flush=True)

for line in sys.stdin:
    asked = json.loads(line)
    if asked["method"] == "connector.hello":
        send({"id": asked["id"], "result": {"protocol": 1, "id": "my.site"}})
    elif asked["method"] == "connector.resolve":
        send({"method": "connector.progress", "params": {"id": asked["id"], "said": "Looking"}})
        number = asked["params"]["url"].rstrip("/").rsplit("/", 1)[1]
        if number.isdigit():
            target = {"url": f"https://files.example.com/{number}.zip"}
            send({"id": asked["id"], "result": {"targets": [target]}})
        else:
            send({"id": asked["id"], "error": {"code": -32001, "message": "Not an item"}})
```

| EDM sends | `params` | The `result` to answer with |
|---|---|---|
| `connector.hello`, first of all | `protocol` (1), `edm` (its version), `locale`, `data_dir`, `network` | `protocol` (1, whatever number EDM sent: the version you wrote for) and your `id`, within 5 seconds |
| `connector.resolve` | What a short one is given | `{"targets": […]}` or `{"choices": […]}`, as above |
| `connector.finished`, only [where it is allowed](#told-of-finished-downloads) | `finished` and `settings` | Anything, as `{}` |
| `connector.cancel`, with no `id` | `id` of the request nobody waits for any more | None. End that request within 5 seconds, or EDM ends the program |

`connector.progress` is `said` for this form. Its `id` may be left out where
`max_inflight` is 1.

`network` says how the person wants the network used: `only_through` (the one
network adapter), `proxy` and `identify_as_dm`. EDM cannot make your program keep
to it, so do.

An error is `{"code", "message"}`, and the message is shown on the download:

| `code` | |
|---|---|
| -32000 | It failed |
| -32001 | Not a link for this connector: EDM fetches the link itself |
| -32002 | Try again later |
| -32003 | It needs setting up, as a key |

When standard input ends, stop: EDM has closed. A program that ended is started
again at the next link, up to three times in a minute.
