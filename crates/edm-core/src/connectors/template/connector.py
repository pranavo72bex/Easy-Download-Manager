# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

import json, sys
ask = json.loads(sys.stdin.readline())
number = ask["url"].rstrip("/").rsplit("/", 1)[1]
print(json.dumps({"targets": [{"url": f"https://files.example.com/{number}.zip"}]}))
