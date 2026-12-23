import json, sys
ask = json.loads(sys.stdin.readline())
number = ask["url"].rstrip("/").rsplit("/", 1)[1]
print(json.dumps({"targets": [{"url": f"https://files.example.com/{number}.zip"}]}))
