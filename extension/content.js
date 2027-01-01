// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

// The page script. Two small things are plain JavaScript, registered before
// anything loads, because they must work on a page whose security policy
// forbids WebAssembly: a click with a key held (Alt leaves a download with
// the browser, Shift hands it to EDM, as the app's rules name them) and the
// page's links for "Download all/selected links".
// The "Download video" panel is written in Rust (crates/edm-catcher/src/content.rs),
// compiled to WebAssembly; a content script cannot be a module, so the
// background puts it in when the page shows media. Message names are those in crates/edm-catcher/src/decide.rs.
(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  // Put in again by the background when it found no page script answering
  // (a tab open before EDM was installed or reloaded). One still connected
  // to EDM stays; one cut off by a reload (its runtime has no id) is replaced.
  const before = globalThis.__dmPage;
  if (typeof before === 'function' ? before() : before) return;
  globalThis.__dmPage = () => {
    try { return Boolean(ext.runtime?.id); } catch { return false; }
  };

  // What document.js saw a video player ask for (on the sites it is
  // registered for), told to the background so the panel's list can offer
  // the picture and sound together. Only from this page, only an address.
  window.addEventListener('message', (event) => {
    const data = event.data;
    if (event.source !== window || data?.source !== 'edm-media-seen' || typeof data.url !== 'string') return;
    try {
      ext.runtime.sendMessage({ type: 'dm.media-seen', url: data.url }).catch(() => {});
    } catch { /* the extension was updated under this page */ }
  });

  // What the page's own answers said about media (document.js passes them on), kept in
  // memory for the panel's list of qualities: the newest few, at most 12 MiB, nowhere else.
  const bodies = [];
  let keptSize = 0;
  globalThis.__dmBodies = bodies;
  window.addEventListener('message', (event) => {
    const data = event.data;
    if (event.source !== window || data?.source !== 'edm-page-body' || typeof data.body !== 'string') return;
    bodies.push(data.body);
    keptSize += data.body.length;
    while (keptSize > 12 * 1024 * 1024 || bodies.length > 40) keptSize -= bodies.shift().length;
  });

  // The person's own last click or key press, as this script saw it (a page cannot make an event
  // that is trusted), and whether a magnet was taken for it: one magnet per gesture, so a page that
  // waits for any click (a cookie banner's) cannot hand EDM a list of torrents (security review,
  // 2026-11-07). The page's user activation alone lasts seconds and is not used up by a message.
  let gestureAt = -Infinity;
  let gestureTaken = false;
  const gesture = (event) => {
    if (!event.isTrusted) return;
    gestureAt = performance.now();
    gestureTaken = false;
  };
  for (const kind of ['pointerdown', 'keydown']) window.addEventListener(kind, gesture, true);
  const GESTURE_FOR_MS = 1500;

  // A magnet link the page opened with script while the person's own click is active (document.js
  // passes it on): taken for EDM as a clicked magnet link is, or opened as the page meant when EDM
  // cannot take it. Never without the person's own gesture, so a page cannot hand EDM a torrent alone.
  window.addEventListener('message', (event) => {
    const data = event.data;
    if (event.source !== window || data?.source !== 'edm-magnet' || typeof data.url !== 'string') return;
    if (!/^magnet:\?/i.test(data.url)) return;
    const open = () => openMagnet(data.url);
    let active = false;
    try { active = navigator.userActivation?.isActive === true; } catch { active = false; }
    const fresh = performance.now() - gestureAt < GESTURE_FOR_MS;
    // A second magnet for the same gesture goes nowhere: the browser too opens one at a time.
    if (fresh && gestureTaken) return;
    if (!active || !fresh || !catchingNow() || privateTab) { open(); return; }
    gestureTaken = true;
    try {
      ext.runtime.sendMessage({ type: 'dm.magnet', src: data.url, frame: '' })
        .then((answer) => { if (!answer?.ok) open(); })
        .catch(open);
    } catch { open(); }
  });

  // The page of the post a LinkedIn player is in, for both panels. The feed's own address names no
  // post, while each post's element names its own (`urn:li:activity:…`), and that post's page
  // lists its video's files to the app without a sign-in.
  globalThis.edmPostOf = (player) => {
    if (!/(^|[.])linkedin[.]com$/.test(location.hostname)) return '';
    const post = (text) => /urn(?::|%3A)li(?::|%3A)(activity|ugcPost|share)(?::|%3A)(\d+)/i.exec(text);
    let found = null;
    for (let el = player; el && !found; el = el.parentElement || el.getRootNode?.().host) {
      for (const { value } of el.attributes) found ||= post(value);
    }
    found ||= post(location.href);
    if (found) return `https://www.linkedin.com/feed/update/urn:li:${found[1]}:${found[2]}`;
    return location.pathname.startsWith('/posts/') ? location.href : '';
  };

  // On a site the app's rules name, the requests whose JSON answers hold the
  // streams its page builds: the page script is told which, and what it reads
  // comes back here to the background, which finds the streams (in Rust, only
  // where the rules for the site name that request). Only from this page.
  try {
    ext.runtime.sendMessage({ type: 'dm.page-rules' }).then((answer) => {
      // The element the site's rule says holds a video's title, for the panel
      // and for the name a download is given.
      if (answer?.ok && typeof answer.title === 'string' && answer.title.length < 300) {
        globalThis.dmTitleRule = answer.title;
      }
      if (answer?.ok && ((Array.isArray(answer.urls) && answer.urls.length)
        || (Array.isArray(answer.finders) && answer.finders.length)
        || (Array.isArray(answer.privateFetches) && answer.privateFetches.length))) {
        window.postMessage({
          source: 'edm-page-rules',
          urls: answer.urls || [],
          finders: answer.finders || [],
          privateFetches: answer.privateFetches || [],
        }, location.origin);
      }
    }).catch(() => {});
  } catch { /* the extension was updated under this page */ }
  window.addEventListener('message', (event) => {
    const data = event.data;
    if (event.source !== window || data?.source !== 'edm-page-answer'
      || typeof data.url !== 'string' || typeof data.body !== 'string') return;
    try {
      ext.runtime.sendMessage({ type: 'dm.page-answer', url: data.url, body: data.body }).catch(() => {});
    } catch { /* the extension was updated under this page */ }
  });

  // A click with a key held: the app's rules (Options › Browser) name the
  // key that leaves a download with the browser (Alt unless changed) and
  // the one that hands it to EDM whatever its type or size (Shift unless
  // changed). The background is told before the download starts.
  // Capturing, so a page that stops the click on its way up cannot hide the
  // key. Both keys are held to isTrusted: the take key hands something over,
  // and in Firefox the keep key has the extension download the link.
  const keys = { keep: 'alt', take: 'shift' };
  // The app's master switch and the popup's "Catch downloads": either
  // off, a magnet link is the browser's.
  let rulesOn = true;
  let popupOn = true;
  // The file types the app catches (empty: every type), and the ones a
  // browser shows in the tab and never downloads, so a click on a link to
  // one starts no download for the downloads list to catch.
  let wanted = null;
  const shownInTab = new Set(['pdf', 'mp4', 'm4v', 'webm', 'ogv', 'mov', 'mp3', 'm4a', 'wav',
    'ogg', 'opus', 'flac', 'aac']);
  const inlineKind = (link) => {
    let url;
    try { url = new URL(link.href); } catch { return false; }
    if (url.protocol !== 'http:' && url.protocol !== 'https:') return false;
    const name = decodeURIComponent(url.pathname).split('/').pop() ?? '';
    const dot = name.lastIndexOf('.');
    if (dot < 1) return false;
    const kind = name.slice(dot + 1).toLowerCase();
    return shownInTab.has(kind) && (wanted === null || wanted.size === 0 || wanted.has(kind));
  };
  const catchingNow = () => rulesOn && popupOn;
  const held = (event, key) => (key === 'alt' && event.altKey)
    || (key === 'shift' && event.shiftKey)
    || (key === 'ctrl' && (event.ctrlKey || event.metaKey));
  const readKeys = (rules) => {
    if (!rules || typeof rules !== 'object') return;
    if (typeof rules.keepKey === 'string') keys.keep = rules.keepKey;
    if (typeof rules.takeKey === 'string') keys.take = rules.takeKey;
    if (typeof rules.enabled === 'boolean') rulesOn = rules.enabled;
    if (Array.isArray(rules.extensions)) {
      wanted = new Set(rules.extensions.map((e) => String(e).trim().replace(/^\./, '').toLowerCase()));
    }
  };
  try {
    ext.storage.local.get(['dm.catch', 'dm.catching']).then((got) => {
      readKeys(got?.['dm.catch']);
      popupOn = got?.['dm.catching'] !== false;
    }).catch(() => {});
    ext.storage.onChanged.addListener((changes) => {
      readKeys(changes?.['dm.catch']?.newValue);
      if (changes && 'dm.catching' in changes) popupOn = changes['dm.catching'].newValue !== false;
    });
  } catch {
    // No storage here; the keys stay as they ship.
  }
  // A private window's clicks are its own: EDM takes nothing from one.
  const privateTab = (() => {
    try { return ext.extension?.inIncognitoContext === true; } catch { return false; }
  })();
  // Opens a magnet link in the browser as the page meant to, marked so document.js lets it through
  // instead of offering it to EDM again.
  const openMagnet = (url) => {
    try { document.documentElement.setAttribute('data-edm-magnet-pass', String(Date.now())); } catch { /* no root */ }
    window.location.href = url;
  };
  document.addEventListener('click', (event) => {
    if (!(event.target instanceof Element)) return;
    // A magnet link is the app's, as a clicked .torrent is: it went to
    // whatever the system opens magnets with, never EDM on macOS or
    // Windows. The background gives it back to the browser when the app
    // cannot take it. Not with the keep key held, nor in a private window,
    // nor for a click a page's script made up: a person's click only, or
    // any page could hand EDM a torrent to fetch.
    const magnet = event.target.closest('a[href]');
    if (magnet && event.isTrusted && event.button === 0 && catchingNow() && !privateTab && !held(event, keys.keep)
        && /^magnet:\?/i.test(String(magnet.href))) {
      event.preventDefault();
      try {
        // Opened by the page itself where EDM does not take it, so the
        // browser's prompt names the site, as it would without EDM, not the
        // extension (torrent check 4).
        ext.runtime.sendMessage({ type: 'dm.magnet', src: String(magnet.href), frame: '' })
          .then((answer) => { if (!answer?.ok) openMagnet(magnet.href); })
          .catch(() => { openMagnet(magnet.href); });
      } catch {
        openMagnet(magnet.href);
      }
      return;
    }
    // A plain click on a link to a file the browser would show in the tab:
    // the app takes it where its rules do, and the link opens as it would
    // have where they do not. A person's click only, with no key held (a
    // key opens a tab or a window, or is the keep and take keys' own).
    if (event.isTrusted && event.button === 0 && catchingNow() && !privateTab
        && !event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
      const shown = event.target.closest('a[href]');
      if (shown && !shown.hasAttribute('download') && inlineKind(shown)) {
        const href = String(shown.href);
        const newTab = shown.target === '_blank';
        const open = () => { if (newTab) window.open(href, '_blank', 'noopener'); else window.location.href = href; };
        event.preventDefault();
        try {
          ext.runtime.sendMessage({ type: 'dm.inline', src: href, frame: '' })
            .then((answer) => { if (!answer?.ok) open(); })
            .catch(open);
        } catch {
          open();
        }
        return;
      }
    }
    // Both keys held to isTrusted: in Firefox the keep key makes the
    // extension download the link itself, so a click a page made up could
    // download any address in the person's name (audit F1).
    const keep = event.isTrusted && held(event, keys.keep);
    const take = !keep && !privateTab && keys.take !== '' && event.isTrusted && held(event, keys.take);
    if (!keep && !take) return;
    const link = event.target.closest('a[href]');
    if (!link) return;
    // The take key hands the link to EDM as its right-click menu does, so
    // the browser does nothing with it: a link that is not a download was
    // opened in a new window instead.
    if (take) event.preventDefault();
    // The property, not the attribute: resolved against the page.
    try {
      ext.runtime.sendMessage({ type: keep ? 'dm.skip' : 'dm.take', src: String(link.href), frame: '' })
        .catch(() => {});
    } catch {
      // The extension was updated or removed under this page.
    }
  }, true);

  // The background's 'dm.track': the first bytes of a file the page's player fetched, read from the
  // page, whose referrer its server checks (issue #56: Bilibili's bilivideo.com mirrors refuse the
  // background's own read with 403). Only https, only the range asked for, no redirect followed,
  // the bytes kept to what was asked; the background reads from them whether it is picture or sound.
  ext.runtime.onMessage.addListener((message, _sender, reply) => {
    if (!message || message.type !== 'dm.track') return false;
    const cap = Math.min(Number(message.cap) || 0, 65536);
    let url;
    try { url = new URL(String(message.url)); } catch { url = null; }
    if (!url || url.protocol !== 'https:' || cap <= 0) {
      reply({ ok: false, why: 'not a file to read' });
      return false;
    }
    fetch(url.href, { headers: { Range: `bytes=0-${cap - 1}` }, credentials: 'include', cache: 'no-store', redirect: 'error' })
      .then((answer) => {
        if (!answer.ok) throw new Error(`its server answered ${answer.status}`);
        return answer.arrayBuffer();
      })
      .then((body) => reply({ ok: true, bytes: Array.from(new Uint8Array(body, 0, Math.min(body.byteLength, cap))) }))
      .catch((why) => reply({ ok: false, why: String(why && why.message || why) }));
    return true;
  });

  // The background's 'dm.links': the addresses a page holds, or the selection holds, in the order a
  // person would look for them: links (`a`, then `area`), images, then for "all links" the frames
  // and every address written in an inline script, and for "selected links" the plain-text
  // addresses in the selection and in a selected textarea (not a selected link's own text).
  // Only addresses are sent; the background keeps web ones, once each.
  const TEXT_ADDRESS = /\bhttps?:\/\/(?:[^\s:@/<>"']+(?::[^\s@/<>"']*)?@)?[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+(?::\d{1,5})?(?:[/?#][^\s<>"'`]*)?/gi;
  const trimmed = (text) => text.replace(/[).,;:!?\]}>'"]+$/, '');
  const addressesIn = (text, limit) => {
    const found = [];
    for (const hit of String(text).matchAll(TEXT_ADDRESS)) {
      found.push(trimmed(hit[0]));
      if (found.length >= limit) break;
    }
    return found;
  };
  ext.runtime.onMessage.addListener((message, _sender, reply) => {
    if (!message || message.type !== 'dm.links') return false;
    const selected = message.selected === true;
    const selection = selected ? window.getSelection() : null;
    const selectionText = selection ? String(selection) : '';
    const inSelection = (node, words) => {
      if (!selected) return true;
      // Inside the selection, or partly inside with its words in the
      // selected text: a link that only touches its edge was not selected.
      if (!selection) return false;
      const whole = selection.containsNode(node, false);
      const partly = words !== '' && selection.containsNode(node, true)
        && selectionText.includes(words);
      return whole || partly;
    };
    const links = [];
    const own = new Set();
    // Each address's words where it has any (a link's text, an image's alt or
    // title), the first found: the app shows them and keeps them as descriptions.
    const texts = {};
    const said = (address, words) => {
      const plain = String(words ?? '').replace(/\s+/g, ' ').trim().slice(0, 200);
      if (plain && typeof address === 'string' && !(address in texts)) texts[address] = plain;
    };
    // The file name a link's `download` attribute gives, the first found: the
    // download is saved under it, as the browser would.
    const names = {};
    for (const node of document.querySelectorAll('a[href]')) {
      const words = (node.textContent ?? '').trim();
      if (!inSelection(node, words)) continue;
      if (typeof node.href === 'string') {
        links.push(node.href);
        said(node.href, words || node.title);
        const given = typeof node.download === 'string' ? node.download.trim() : '';
        if (given && !(node.href in names)) names[node.href] = given.slice(0, 200);
      }
      if (selected) own.add(words);
    }
    for (const node of document.querySelectorAll('area[href]')) {
      if (inSelection(node, '') && typeof node.href === 'string') {
        links.push(node.href);
        said(node.href, node.alt || node.title);
      }
    }
    for (const node of document.querySelectorAll('img')) {
      const src = node.currentSrc || node.src;
      if (src && inSelection(node, '')) {
        links.push(src);
        said(src, node.alt || node.title);
      }
    }
    if (!selected) {
      for (const frame of document.querySelectorAll('iframe[src]')) {
        if (typeof frame.src === 'string') links.push(frame.src);
      }
      // Addresses a page writes into its scripts (a gallery's list, a player's config).
      let looked = 0;
      for (const script of document.querySelectorAll('script:not([src])')) {
        const text = script.textContent || '';
        if (text.length > 500000 || looked >= 200) continue;
        for (const found of addressesIn(text.replace(/\\\//g, '/'), 200 - looked)) {
          links.push(found);
          looked += 1;
        }
      }
    } else {
      // Addresses typed in the selected text or in a selected textarea / text box.
      const typed = [selectionText];
      const active = document.activeElement;
      if (active && (active.tagName === 'TEXTAREA' || active.tagName === 'INPUT')) {
        try { typed.push(String(active.value || '').slice(active.selectionStart, active.selectionEnd)); } catch { /* not a text box */ }
      }
      for (const text of typed) {
        for (const found of addressesIn(text, 500)) {
          if (!own.has(found)) links.push(found);
        }
      }
    }
    reply({ links, texts, names });
    return false;
  });

  // The panel's WebAssembly is loaded only once the page shows media: it
  // is half a megabyte, and every page and every frame (an advert's, a
  // widget's) loaded and compiled it whether or not it ever held a player.
  // Looked for in the document as it changes (at most once a second), under
  // the pointer inside components that keep their player in a shadow root,
  // and on a play the page starts.
  let loading = false;
  // Where the panel's WebAssembly cannot load (a page whose security policy forbids it:
  // Reddit's), a plain-JavaScript panel does the same job with the same messages to the
  // background: a button over the video, the list of what it comes in, and a line to
  // say it was sent. Only a click the person made on the panel as drawn counts, as in the full panel.
  const lite = (() => {
    let host = null;
    let parts = null;
    let current = null;
    let busy = false;
    let hideTimer = null;
    let lastScan = 0;
    // A word in the browser's language from the extension's catalog (extension/_locales, keys
    // as crates/edm-catcher/src/words.rs names them), its English where the browser gives none.
    const t = (key, english) => {
      try { return ext.i18n.getMessage(key) || english; } catch { return english; }
    };
    // The background's own answers, in English, said in the browser's language as the full panel
    // says them (words::answered); anything else (a reason from the app) is said as it came.
    const ANSWERS = [
      ['panelAppReading', 'the EDM app is reading this page for its video'],
      ['panelAppHas', 'the EDM app has it'],
      ['panelAppDownloading', 'the EDM app is downloading it'],
    ];
    const answered = (text) => {
      const known = ANSWERS.find(([, english]) => english === text);
      return known ? t(known[0], known[1]) : text;
    };
    const STYLE = ':host{all:initial;position:fixed;z-index:2147483647;display:none}'
      + '.bar{display:flex;font:600 13px system-ui,sans-serif;color:#fff;background:rgba(32,32,32,.94);'
      + 'border:1px solid rgba(255,255,255,.25);border-radius:6px;overflow:hidden}'
      + 'button{all:unset;cursor:pointer;padding:6px 10px;font:inherit;color:inherit}'
      + 'button:hover,button:focus-visible{background:#0a64d8}'
      + '.x{padding:6px 8px;font-weight:400;border-left:1px solid rgba(255,255,255,.25)}'
      + '.list{margin-top:4px;background:rgba(32,32,32,.96);border:1px solid rgba(255,255,255,.25);'
      + 'border-radius:6px;overflow:hidden auto;max-height:260px;max-width:320px}'
      + '.list button{display:block;width:100%;box-sizing:border-box;padding:8px 12px;font-weight:400;'
      + 'white-space:normal;overflow-wrap:anywhere;border-top:1px solid rgba(255,255,255,.15)}'
      + '.say{margin-top:4px;padding:6px 10px;background:rgba(32,32,32,.94);border-radius:6px;color:#ddd;'
      + 'font:12px system-ui,sans-serif;max-width:320px;overflow-wrap:anywhere}'
      + '[hidden]{display:none!important}';
    const build = () => {
      host = document.createElement('edm-panel-lite');
      const root = host.attachShadow({ mode: 'open' });
      const style = document.createElement('style');
      style.textContent = STYLE;
      const bar = document.createElement('div');
      bar.className = 'bar';
      const go = document.createElement('button');
      go.textContent = t('panelDownloadVideo', 'Download video');
      const close = document.createElement('button');
      close.className = 'x';
      close.textContent = '×';
      close.setAttribute('aria-label', t('panelHide', 'Hide'));
      bar.append(go, close);
      const list = document.createElement('div');
      list.className = 'list';
      list.hidden = true;
      const say = document.createElement('div');
      say.className = 'say';
      say.hidden = true;
      root.append(style, bar, list, say);
      parts = { go, close, list, say };
      // Reset to a plain box; the browser's own popover rules would centre and frame it.
      // Said outright: the page's own rules (a hidden or see-through <html>) reach it by inheritance.
      host.style.cssText = 'position:fixed;inset:auto;margin:0;padding:0;border:0;background:none;'
        + 'overflow:visible;width:auto;height:auto;display:none;color:inherit;visibility:visible;opacity:1;'
        + 'pointer-events:auto;transform:none;filter:none;clip-path:none;';
      document.documentElement.appendChild(host);
      // In the top layer, where a page's own player (Reddit's) cannot be drawn over it.
      try { host.setAttribute('popover', 'manual'); host.showPopover(); } catch (e) { /* an older browser: z-index it is */ }
      host.addEventListener('mouseenter', () => clearTimeout(hideTimer));
      go.addEventListener('click', (event) => { if (pressed(event)) ask(); });
      close.addEventListener('click', (event) => { if (pressed(event)) hide(); });
    };
    // A click counts only while the panel is as EDM drew it, as the full panel's `as_drawn` asks:
    // a page cannot press it, but it can restyle the element that holds it (see-through, over the
    // whole window) so that a person's next click anywhere lands on it and hands the page's
    // choice of file to EDM.
    const asDrawn = () => {
      if (!host) return false;
      let style;
      try { style = getComputedStyle(host); } catch { return false; }
      const r = host.getBoundingClientRect();
      return parseFloat(style.opacity) >= 0.99 && style.visibility === 'visible'
        && style.filter === 'none' && style.clipPath === 'none' && r.width <= 480 && r.height <= 640;
    };
    const pressed = (event) => event.isTrusted && asDrawn();
    const hide = () => {
      if (host) host.style.display = 'none';
      if (parts) { parts.list.hidden = true; parts.say.hidden = true; }
      current = null;
    };
    // Left up while it is working or its list is open; a message it gave ends it for sure.
    const hideSoon = (ms, last) => {
      clearTimeout(hideTimer);
      hideTimer = setTimeout(() => {
        if (last) { hide(); return; }
        if (busy || (parts && !parts.list.hidden) || host?.matches(':hover')) { hideSoon(ms); return; }
        hide();
      }, ms);
    };
    const said = (text) => {
      parts.say.textContent = text || '';
      parts.say.hidden = !text;
    };
    const send = (message) => ext.runtime.sendMessage({ frame: location.href, ...message });
    const srcOf = () => (current && (current.currentSrc || current.src)) || '';
    // The post's page, first in the list: read by the app, and named by it, as the feed's title
    // names no video.
    const postLine = () => {
      const post = globalThis.edmPostOf(current);
      return post ? [{ post, line: t('panelDownloadVideo', 'Download video') }] : [];
    };
    const finish = async (extra) => {
      parts.list.hidden = true;
      said(t('panelSending', 'Sending to EDM…'));
      let reply;
      // The page's title, else its og:title, as reference A names a video.
      let ruled = '';
      try {
        if (globalThis.dmTitleRule) ruled = (document.querySelector(globalThis.dmTitleRule)?.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 300);
      } catch { /* a selector the page cannot read */ }
      const title = ruled || document.title.trim()
        || (document.querySelector('meta[property="og:title"]')?.getAttribute('content') || '').trim();
      try { reply = await send({ type: 'dm.media', src: extra.url || (extra.fields.frame ? '' : srcOf()), title, ...extra.fields }); } catch (e) { reply = { ok: false, said: t('panelUpdated', 'EDM was updated: reload this page to use it') }; }
      said(reply?.ok ? t('panelSent', 'Sent to EDM') + '. ' + (extra.label ? extra.label + ': ' : '') + answered(reply.said || '') : (reply?.said || t('panelNotTaken', 'EDM could not take it')));
      hideSoon(2500, true);
    };
    // What the page itself names for this player: Reddit's player element carries the address of
    // its HLS playlist (picture and sound together) in its `src`, where the MP4 files it loads
    // are the picture alone.
    const playerLines = () => {
      const lines = [];
      for (let el = current, i = 0; el && i < 12; el = el.parentElement || (el.getRootNode && el.getRootNode().host) || null, i++) {
        const src = (el.localName === 'shreddit-player' || el.localName === 'shreddit-player-2') ? el.getAttribute('src') : null;
        if (src && /^https?:/i.test(src) && /[.]m3u8([?]|$)/i.test(src)) {
          // The label goes to the app in English, as the app's own lists name it; the panel shows
          // the line, in the browser's language.
          lines.push({ url: src, label: 'HLS stream, best quality', line: t('panelHls', 'HLS stream, best quality'), shown: true });
          break;
        }
      }
      return lines;
    };
    const choose = (choice) => finish({
      url: choice.url || '',
      label: (choice.shown ? choice.line : choice.label) || '',
      fields: {
        ...(choice.post ? { frame: choice.post, title: '' } : {}),
        ...(choice.quality ? { quality: choice.quality } : {}),
        ...(choice.label ? { label: choice.label } : {}),
        ...(choice.sound ? { sound: choice.sound } : {}),
      },
    });
    const ask = async () => {
      if (busy || !current) return;
      busy = true;
      said(t('panelReading', 'Reading qualities…'));
      try {
        // Asked now: the panel may have let go of the player by the time the app answers.
        const post = postLine();
        const reply = await send({ type: 'dm.formats', src: srcOf() });
        said('');
        if (!reply?.ok && !post.length) { said(reply?.said || t('panelNoAnswer', 'EDM did not answer')); hideSoon(5000, true); return; }
        const given = Array.isArray(reply?.choices) ? reply.choices : [];
        const choices = [...post, ...playerLines().filter((l) => !given.some((g) => g.url === l.url)), ...given];
        if (choices.length === 0) await finish({ fields: {} });
        else if (choices.length === 1) await choose(choices[0]);
        else {
          parts.list.textContent = '';
          for (const choice of choices) {
            const item = document.createElement('button');
            item.textContent = choice.line || choice.label || t('panelDownload', 'Download');
            item.addEventListener('click', (event) => { if (pressed(event)) choose(choice); });
            parts.list.appendChild(item);
          }
          parts.list.hidden = false;
        }
      } catch (e) {
        said(t('panelFailed', 'EDM did not answer. Try again, or right-click the video and choose Download media with EDM.'));
        hideSoon(5000, true);
      } finally { busy = false; }
    };
    // The media under a point, followed into open shadow roots as the full panel's hit test is.
    const mediaIn = (root, x, y, depth) => {
      let stack = [];
      try { stack = root.elementsFromPoint(x, y); } catch { return null; }
      const direct = stack.find((e) => e.tagName === 'VIDEO' || e.tagName === 'AUDIO');
      if (direct) return direct;
      if (depth < 4) {
        for (const e of stack) {
          if (e.shadowRoot) {
            const found = mediaIn(e.shadowRoot, x, y, depth + 1);
            if (found) return found;
          }
        }
      }
      return null;
    };
    const place = (video) => {
      const r = video.getBoundingClientRect();
      if (r.width < 150 || r.height < 100) return;
      if (!host) build();
      current = video;
      host.style.left = Math.max(0, Math.min(window.innerWidth - 240, r.right - 240 - 8)) + 'px';
      host.style.top = Math.max(0, r.top + 8) + 'px';
      host.style.display = 'block';
      hideSoon(4000);
    };
    const onMove = (event) => {
      if (Date.now() - lastScan < 150) return;
      lastScan = Date.now();
      if (host && event.composedPath().includes(host)) { clearTimeout(hideTimer); return; }
      const video = mediaIn(document, event.clientX, event.clientY, 0);
      if (video) place(video);
    };
    return {
      start: () => document.addEventListener('mousemove', onMove, { capture: true, passive: true }),
    };
  })();
  // Where the pointer last was, and what last played, handed over once the
  // panel has loaded: the move or the play that loaded it is over by then,
  // and a pointer resting on a player sends no other.
  let point = null;
  let played = null;
  const load = () => {
    if (loading) return;
    loading = true;
    stop();
    (async () => {
      // Put into this frame by the background (pkg/panel.js), which
      // leaves the panel's functions here once its WebAssembly is ready.
      const put = await ext.runtime.sendMessage({ type: 'dm.panel-load' });
      if (!put?.ok) throw new Error(put?.said ?? 'the panel was not put in');
      const edm = await globalThis.__dmPanelCode;
      edm.content_start(ext);
      if (played) edm.content_played(played);
      else if (point) edm.content_pointer(point.x, point.y);
    })().catch((e) => { console.debug('EDM:', e); lite.start(); });
  };
  const hasMedia = (root) => {
    try { return root.querySelector('video, audio') !== null; } catch { return false; }
  };
  // Media under a point inside components, following shadow roots four
  // deep as the panel's own hit test does: a player inside a component
  // inside another was seen only as the outer one.
  const mediaUnder = (root, x, y, depth) => {
    let stack = [];
    try { stack = root.elementsFromPoint(x, y); } catch { return false; }
    return stack.some((e) => e.shadowRoot && (hasMedia(e.shadowRoot)
      || (depth < 4 && mediaUnder(e.shadowRoot, x, y, depth + 1))));
  };
  let pending = false;
  const look = () => {
    if (loading || pending) return;
    pending = true;
    setTimeout(() => {
      pending = false;
      if (!loading && hasMedia(document)) load();
    }, 1000);
  };
  // At most twice a second, and again at the end of each half second for
  // where the pointer went meanwhile: one that entered a player just after
  // a look elsewhere was not looked at again.
  let lastLook = 0;
  let later = null;
  const lookAtPoint = () => {
    later = null;
    lastLook = Date.now();
    if (!loading && point && mediaUnder(document, point.x, point.y, 0)) load();
  };
  const onPointer = (event) => {
    point = { x: event.clientX, y: event.clientY };
    const wait = 500 - (Date.now() - lastLook);
    if (wait <= 0) lookAtPoint();
    else if (!later) later = setTimeout(lookAtPoint, wait);
  };
  const onPlay = (event) => {
    if (event.target instanceof Element) played = event.target;
    load();
  };
  const observer = new MutationObserver(look);
  const stop = () => {
    if (later) clearTimeout(later);
    observer.disconnect();
    document.removeEventListener('mousemove', onPointer, true);
    document.removeEventListener('play', onPlay, true);
  };
  if (hasMedia(document)) {
    load();
  } else {
    observer.observe(document.documentElement ?? document, { childList: true, subtree: true });
    document.addEventListener('mousemove', onPointer, { capture: true, passive: true });
    document.addEventListener('play', onPlay, true);
  }
})();
