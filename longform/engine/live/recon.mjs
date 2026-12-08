// Probes YouTube's live mobile site and reports its structure: element names, data keys, ad fields, events it listens to.
// Read-only: it loads a handful of public pages, signed out, and changes nothing.
//
//   node engine/live/recon.mjs            both engines
//   node engine/live/recon.mjs webkit     one engine
import { webkit, chromium, devices } from 'playwright';
import fs from 'node:fs/promises';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const OUT = path.join(HERE, 'out');
const HELPERS = await fs.readFile(path.join(HERE, 'recon-helpers.js'), 'utf8');
vm.runInThisContext(HELPERS);
const R = globalThis.__recon;

// Runs before any site script. Records which events the site listens to, and keeps the
// data the first HTML response assigns to the page.
const SPY = `(() => {
  const seen = Object.create(null);
  const src = Object.create(null);
  const WATCH = /^(visibilitychange|webkitvisibilitychange|pagehide|pageshow|freeze|resume|blur|focus|webkitpresentationmodechanged|enterpictureinpicture|leavepictureinpicture|webkitbeginfullscreen|webkitendfullscreen|fullscreenchange|webkitfullscreenchange|state-navigatestart|state-navigateend|state-change|yt-navigate-start|yt-navigate-finish|popstate)$/;
  const orig = EventTarget.prototype.addEventListener;
  EventTarget.prototype.addEventListener = function (type, fn) {
    try {
      const t = this === window ? 'window' : this === document ? 'document'
        : (this && this.tagName ? this.tagName.toLowerCase() : ((this && this.constructor && this.constructor.name) || 'other'));
      const k = t + ':' + type;
      seen[k] = (seen[k] || 0) + 1;
      if (WATCH.test(type) && fn && (src[k] = src[k] || []).length < 3) {
        const body = typeof fn === 'function' ? Function.prototype.toString.call(fn)
          : (fn && fn.handleEvent ? 'obj:' + Function.prototype.toString.call(fn.handleEvent) : String(fn));
        src[k].push(body.slice(0, 420));
      }
    } catch (e) {}
    return orig.apply(this, arguments);
  };
  Object.defineProperty(window, '__reconListeners', { value: { seen, src } });
  const initial = {};
  Object.defineProperty(window, '__reconInitial', { value: initial });
  for (const name of ['ytInitialData', 'ytInitialPlayerResponse', 'ytInitialReelWatchSequenceResponse']) {
    let val;
    try {
      Object.defineProperty(window, name, {
        configurable: true, enumerable: true,
        get() { return val; },
        set(v) { val = v; initial[name] = v; }
      });
    } catch (e) {}
  }
  const pip = [];
  Object.defineProperty(window, '__reconPip', { value: pip });
  try {
    const d = Object.getOwnPropertyDescriptor(HTMLVideoElement.prototype, 'disablePictureInPicture');
    if (d && d.set) {
      Object.defineProperty(HTMLVideoElement.prototype, 'disablePictureInPicture', {
        configurable: true, enumerable: d.enumerable, get: d.get,
        set(v) { if (pip.length < 6) pip.push('set disablePictureInPicture=' + v + ' ' + String(new Error().stack).split('\\n').slice(1, 4).join(' | ').slice(0, 300)); return d.set.call(this, v); }
      });
    }
    const setAttr = Element.prototype.setAttribute;
    Element.prototype.setAttribute = function (n, v) {
      if (this instanceof HTMLVideoElement && /pictureinpicture|controlslist|playsinline/i.test(n) && pip.length < 12) pip.push('setAttribute ' + n + '=' + v);
      return setAttr.apply(this, arguments);
    };
  } catch (e) { pip.push('spy failed ' + e); }
})();`;

// Runs in the page.
function collect(extraSelectors) {
  const R = window.__recon;
  const trim = (s, n) => String(s || '').replace(/<svg[\s\S]*?<\/svg>/g, '<svg/>').replace(/\s+/g, ' ').slice(0, n);
  const MARK_AD = /(^|[-_ ])ads?([-_ ]|$)|promot|sponsor|masthead|companion|mealbar|upsell|premium|open-?app|enforcement/i;
  const tags = {};
  const marks = {};
  for (const el of document.querySelectorAll('*')) {
    const t = el.tagName.toLowerCase();
    if (t.includes('-')) tags[t] = (tags[t] || 0) + 1;
    const cls = typeof el.className === 'string' ? el.className : '';
    const hay = t + ' ' + cls + ' ' + (el.id || '');
    if (/shorts|reel/i.test(hay)) {
      const k = 'S ' + t + (el.id ? '#' + el.id : '') + cls.split(/\s+/).filter((c) => /shorts|reel/i.test(c)).map((c) => '.' + c).join('');
      marks[k] = (marks[k] || 0) + 1;
    }
    if (MARK_AD.test(hay)) {
      const k = 'A ' + t + (el.id ? '#' + el.id : '') + cls.split(/\s+/).filter((c) => MARK_AD.test(c)).map((c) => '.' + c).join('');
      marks[k] = (marks[k] || 0) + 1;
    }
  }
  const sortTop = (h, n) => Object.fromEntries(Object.entries(h).sort((a, b) => b[1] - a[1]).slice(0, n));

  const probes = [
    'ytm-app', 'ytm-pivot-bar-renderer', 'ytm-pivot-bar-item-renderer', 'ytm-mobile-topbar-renderer',
    'ytm-reel-shelf-renderer', 'ytm-shorts-lockup-view-model', 'ytm-shorts-lockup-view-model-v2', 'grid-shelf-view-model',
    'ytm-rich-section-renderer', 'ytm-rich-shelf-renderer', 'ytm-rich-item-renderer', 'ytm-item-section-renderer',
    'ytm-video-with-context-renderer', 'ytm-compact-video-renderer', 'yt-lockup-view-model', 'ytm-media-item',
    'ytm-promoted-sparkles-web-renderer', 'ytm-promoted-video-renderer', 'ytm-companion-ad-renderer', 'ytm-companion-slot',
    'ad-slot-renderer', 'ytm-ad-slot-renderer', 'ytm-in-feed-ad-layout-renderer', 'ytm-statement-banner-renderer',
    'ytm-mealbar-promo-renderer', 'ytm-chip-cloud-chip-renderer', 'yt-chip-cloud-chip-renderer', 'yt-tab-shape', 'ytm-tab-renderer',
    'a[href^="/shorts"]', '[is-shorts]', '.pivot-shorts', '[data-style*="SHORT" i]', '[overlay-style="SHORTS"]',
    '#player', '#player-container-id', 'ytm-player', '.html5-video-player', '#movie_player', 'ytm-custom-control',
    '.player-controls-top', '.player-controls-content', '.ytp-ad-module', '.video-ads', '.ad-showing', '.ad-interrupting',
    'ytm-single-column-watch-next-results-renderer', 'ytm-slim-video-metadata-section-renderer',
    'ytm-shorts-player', 'ytm-reel-player-overlay-renderer', 'shorts-video', 'ytm-reel-app', 'shorts-carousel',
    'ytm-consent-bump-v2-renderer', 'ytm-upsell-dialog-renderer', 'ytm-enforcement-message-view-model', 'ytm-popup-container',
    'ytm-search-filter-group-renderer', 'ytm-feed-nudge-renderer', 'ytm-feed-filter-chip-bar-renderer'
  ].concat(extraSelectors || []);
  const found = {};
  for (const q of probes) {
    try {
      const els = [...document.querySelectorAll(q)];
      if (els.length) found[q] = { n: els.length, s: trim(els[0].outerHTML, 520) };
    } catch (e) { found[q] = { error: String(e) }; }
  }

  const skel = (root, maxDepth, budget) => {
    const lines = [];
    const go = (el, d) => {
      if (!el || lines.length >= budget || d > maxDepth) return;
      const cls = typeof el.className === 'string' && el.className ? '.' + el.className.trim().split(/\s+/).slice(0, 5).join('.') : '';
      const aria = el.getAttribute && el.getAttribute('aria-label');
      lines.push(' '.repeat(d) + el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + cls + (aria ? ' [' + aria.slice(0, 40) + ']' : ''));
      for (const c of el.children) go(c, d + 1);
    };
    go(root, 0);
    return lines;
  };

  const video = document.querySelector('video');
  let videoInfo = null;
  if (video) {
    const chain = [];
    for (let e = video, i = 0; e && i < 9; e = e.parentElement, i++) {
      chain.push(e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + (typeof e.className === 'string' && e.className ? '.' + e.className.trim().split(/\s+/).slice(0, 6).join('.') : ''));
    }
    const r = video.getBoundingClientRect();
    videoInfo = {
      attrs: Object.fromEntries([...video.attributes].map((a) => [a.name, a.value.slice(0, 100)])),
      disablePictureInPicture: video.disablePictureInPicture,
      webkitSetPresentationMode: typeof video.webkitSetPresentationMode,
      requestPictureInPicture: typeof video.requestPictureInPicture,
      webkitEnterFullscreen: typeof video.webkitEnterFullscreen,
      pictureInPictureEnabled: document.pictureInPictureEnabled,
      fullscreenEnabled: document.fullscreenEnabled === undefined ? document.webkitFullscreenEnabled : document.fullscreenEnabled,
      paused: video.paused, muted: video.muted, readyState: video.readyState, duration: video.duration, currentTime: video.currentTime,
      src: String(video.currentSrc || video.src || '').slice(0, 60),
      rect: [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)],
      chain,
      videoCount: document.querySelectorAll('video').length
    };
  }
  const playerRoot = document.querySelector('#player-container-id') || document.querySelector('ytm-player') || (video && video.closest('.html5-video-player'));
  const playerButtons = playerRoot ? [...playerRoot.querySelectorAll('button, [role="button"], a')].slice(0, 45).map((b) => ({
    label: (b.getAttribute('aria-label') || b.textContent || '').trim().slice(0, 40),
    cls: String(b.className || '').slice(0, 90)
  })) : null;

  const cfg = (k) => { try { return window.ytcfg && window.ytcfg.get ? window.ytcfg.get(k) : undefined; } catch (e) { return 'err ' + e; } };
  const flags = cfg('EXPERIMENT_FLAGS') || {};
  const flagPick = {};
  for (const k of Object.keys(flags)) {
    if (/pip|picture|background|shorts|adblock|ad_block|ab_det|enforce|visibility|miniplayer|sabr|ssdai|dai_/i.test(k) && Object.keys(flagPick).length < 90) flagPick[k] = flags[k];
  }
  const ctx = cfg('INNERTUBE_CONTEXT');
  const parseMaybe = (v) => { if (typeof v === 'string') { try { return JSON.parse(v); } catch (e) { return null; } } return v; };
  const initial = window.__reconInitial || {};
  const initialSummary = {};
  for (const k of Object.keys(initial)) {
    const raw = initial[k];
    const v = parseMaybe(raw);
    initialSummary[k] = {
      type: typeof raw,
      length: typeof raw === 'string' ? raw.length : undefined,
      topKeys: v && typeof v === 'object' ? Object.keys(v).slice(0, 30) : null,
      hist: v ? R.rendererHist(v) : null,
      paths: v ? R.interestingPaths(v) : null,
      player: k === 'ytInitialPlayerResponse' ? R.summarizePlayer(v) : undefined
    };
  }
  const L = window.__reconListeners || { seen: {}, src: {} };
  const seenPick = {};
  for (const k of Object.keys(L.seen)) {
    if (/^(window|document|video|ytm-app|body|html):/.test(k)) seenPick[k] = L.seen[k];
  }
  const anchors = (q, n) => [...new Set([...document.querySelectorAll(q)].map((a) => a.getAttribute('href')))].slice(0, n);

  return {
    title: document.title,
    url: location.href,
    htmlAttrs: Object.fromEntries([...document.documentElement.attributes].map((a) => [a.name, a.value.slice(0, 80)])),
    bodyClass: document.body && document.body.className,
    tags: sortTop(tags, 170),
    marks: sortTop(marks, 110),
    found,
    pivotBar: trim((document.querySelector('ytm-pivot-bar-renderer') || {}).outerHTML, 3200),
    topBar: trim((document.querySelector('ytm-mobile-topbar-renderer') || {}).outerHTML, 2200),
    chips: [...document.querySelectorAll('ytm-chip-cloud-chip-renderer, yt-chip-cloud-chip-renderer, yt-tab-shape, .yt-tab-shape-wiz__tab, [role="tab"]')].slice(0, 30).map((e) => (e.textContent || '').trim().slice(0, 30)),
    links: { shorts: anchors('a[href*="/shorts"]', 12), watch: anchors('a[href^="/watch"]', 8) },
    video: videoInfo,
    playerSkeleton: playerRoot ? skel(playerRoot, 8, 150) : null,
    playerButtons,
    playerClass: (document.querySelector('.html5-video-player') || {}).className || null,
    yt: {
      client: cfg('INNERTUBE_CLIENT_NAME'), version: cfg('INNERTUBE_CLIENT_VERSION'), loggedIn: cfg('LOGGED_IN'),
      ctxClient: R.clip(ctx && ctx.client, 1100), playerJs: cfg('PLAYER_JS_URL'), flags: flagPick,
      flagCount: Object.keys(flags).length,
      globals: Object.keys(window).filter((k) => /^(yt|_yt|_lact|ytcfg|ytplayer|ytInitial)/.test(k)).slice(0, 60),
      lact: typeof window._lact
    },
    initial: initialSummary,
    listeners: { seen: seenPick, src: L.src, total: Object.keys(L.seen).length },
    pipSpy: window.__reconPip || null,
    visibility: { state: document.visibilityState, hidden: document.hidden },
    bodyText: (document.body ? document.body.innerText : '').replace(/\s+/g, ' ').slice(0, 700)
  };
}

function shortUrl(u) {
  try {
    const x = new URL(u);
    return x.host + x.pathname + (x.search ? '?' + [...x.searchParams.keys()].slice(0, 8).join('&') : '');
  } catch { return String(u).slice(0, 120); }
}
const topCounts = (h, n) => Object.fromEntries(Object.entries(h).sort((a, b) => b[1] - a[1]).slice(0, n));
const ascii = (s) => s.replace(/[\u007f-￿]/g, (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'));

function emit(label, obj) {
  const s = ascii(JSON.stringify(obj));
  const size = 3000;
  const n = Math.ceil(s.length / size);
  console.log(`@@RECON-BEGIN ${label} ${s.length} ${n}`);
  for (let i = 0; i < n; i++) console.log(`@@R ${label} ${i} ` + s.slice(i * size, (i + 1) * size));
  console.log(`@@RECON-END ${label}`);
}

async function probe(browserType, name) {
  const report = { browser: name, steps: {} };
  let browser;
  try {
    // In a container whose traffic goes through a proxy, the browser has to be told about it.
    const proxy = process.env.HTTPS_PROXY || process.env.https_proxy;
    browser = await browserType.launch(proxy && !process.env.RECON_OFFLINE ? { proxy: { server: proxy } } : {});
  } catch (e) {
    report.launchError = String(e).slice(0, 500);
    return report;
  }
  const device = devices['iPhone 17'] || devices['iPhone 15'];
  report.userAgent = device.userAgent;
  report.browserVersion = browser.version();
  const context = await browser.newContext({ ...device, deviceScaleFactor: 2, locale: 'en-US', timezoneId: 'America/Los_Angeles' });
  await context.addInitScript({ content: HELPERS });
  await context.addInitScript({ content: SPY });
  if (process.env.RECON_OFFLINE) {
    // Self-test without the network: every request gets a small stand-in page.
    const fixture = await fs.readFile(path.join(HERE, 'offline-fixture.html'), 'utf8');
    await context.route('**/*', (route) => route.fulfill({ status: 200, contentType: 'text/html', body: fixture }));
  }
  const page = await context.newPage();
  let net = [];
  let reqs = {};
  let errors = [];
  page.on('pageerror', (e) => { if (errors.length < 6) errors.push(String(e).slice(0, 200)); });
  page.on('request', (req) => {
    try {
      const u = new URL(req.url());
      const k = u.host + u.pathname.split('/').slice(0, 4).join('/');
      reqs[k] = (reqs[k] || 0) + 1;
    } catch {}
  });
  page.on('response', async (resp) => {
    const url = resp.url();
    if (!/\/youtubei\/v1\/|get_watch|\/api\/stats\/ads|\/pagead\/|doubleclick|\/ptracking|midroll/.test(url)) return;
    const req = resp.request();
    const entry = { url: shortUrl(url), status: resp.status(), via: req.resourceType(), method: req.method() };
    net.push(entry);
    if (!/\/youtubei\/v1\/(player|next|browse|search|reel|get_watch)|get_watch/.test(url)) return;
    try {
      const body = req.postData();
      if (body && /\/player|get_watch/.test(url)) {
        const j = JSON.parse(body);
        entry.reqKeys = Object.keys(j);
        entry.reqClient = R.clip(j.context && j.context.client, 900);
        entry.reqPlayback = R.clip(j.playbackContext, 700);
        entry.reqExtras = R.clip(Object.fromEntries(Object.entries(j).filter(([k]) => !/^(context|playbackContext)$/.test(k))), 500);
      }
    } catch (e) { entry.reqError = String(e).slice(0, 100); }
    try {
      const text = await resp.text();
      entry.bytes = text.length;
      const json = JSON.parse(text);
      entry.hist = R.rendererHist(json);
      entry.paths = R.interestingPaths(json);
      for (const part of Array.isArray(json) ? json : [json]) {
        const pr = part && (part.playerResponse || (part.playabilityStatus ? part : null));
        if (pr) entry.player = R.summarizePlayer(pr);
      }
    } catch (e) { entry.error = String(e).slice(0, 140); }
  });

  const settle = async (ms) => { await page.waitForTimeout(ms); };
  const shot = async (key) => {
    try { await page.screenshot({ path: path.join(OUT, `${name}-${key}.jpg`), type: 'jpeg', quality: 50 }); } catch (e) { /* a failed picture must not lose the data */ }
  };
  const finish = (s) => { s.net = net; s.requests = topCounts(reqs, 45); s.errors = errors; };
  const begin = () => { net = []; reqs = {}; errors = []; };

  async function step(key, url, opts = {}) {
    begin();
    const s = { url };
    report.steps[key] = s;
    try {
      const resp = await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 60000 });
      s.httpStatus = resp && resp.status();
      if (resp) {
        const h = resp.headers();
        s.csp = R.clip(h['content-security-policy'] || h['content-security-policy-report-only'] || '', 1800);
        s.cspMode = h['content-security-policy'] ? 'enforced' : (h['content-security-policy-report-only'] ? 'report-only' : 'none');
        s.cspReportOnly = R.clip(h['content-security-policy-report-only'] || '', 900);
        try {
          const html = await resp.text();
          s.htmlBytes = html.length;
          const count = (re) => (html.match(re) || []).length;
          s.htmlMentions = {
            adPlacements: count(/adPlacements/g), playerAds: count(/playerAds/g), adSlots: count(/adSlots/g),
            reelShelfRenderer: count(/reelShelfRenderer/g), shortsLockupViewModel: count(/shortsLockupViewModel/g),
            ytInitialData: count(/ytInitialData/g), ytInitialPlayerResponse: count(/ytInitialPlayerResponse/g)
          };
          const around = (needle) => { const i = html.indexOf(needle); return i < 0 ? null : html.slice(Math.max(0, i - 60), i + 150); };
          s.htmlAssign = { data: around('ytInitialData'), player: around('ytInitialPlayerResponse') };
        } catch (e) { s.htmlError = String(e).slice(0, 120); }
      }
      await settle(opts.settle ?? 7000);
      if (/consent\./.test(page.url())) {
        s.consentWall = page.url().slice(0, 120);
        try {
          await page.locator('button:has-text("Reject all"), button:has-text("Accept all")').first().click({ timeout: 5000 });
          await settle(6000);
        } catch (e) { s.consentError = String(e).slice(0, 160); }
      }
      await shot(key);
      if (opts.tapVideo) {
        try {
          const box = await page.evaluate(() => { const v = document.querySelector('video'); if (!v) return null; const r = v.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
          if (box) { await page.touchscreen.tap(box[0], box[1]); await settle(900); await shot(key + '-controls'); }
          s.playerAfterTap = await page.evaluate(() => ({
            playerClass: (document.querySelector('.html5-video-player') || {}).className || null,
            adShowing: !!document.querySelector('.ad-showing, .ad-interrupting'),
            adModule: (document.querySelector('.ytp-ad-module, .video-ads') || {}).innerHTML ? String(document.querySelector('.ytp-ad-module, .video-ads').innerHTML).replace(/\s+/g, ' ').slice(0, 500) : null,
            paused: (document.querySelector('video') || {}).paused,
            time: (document.querySelector('video') || {}).currentTime
          }));
        } catch (e) { s.tapError = String(e).slice(0, 200); }
      }
      s.domTop = opts.domBeforeScroll ? await page.evaluate(collect, opts.extra || []) : undefined;
      for (let i = 0; i < (opts.scrolls ?? 3); i++) {
        await page.evaluate(() => window.scrollBy(0, 2200));
        await settle(1400);
      }
      s.finalUrl = page.url();
      s.dom = await page.evaluate(collect, opts.extra || []);
    } catch (e) {
      s.error = String((e && e.stack) || e).slice(0, 700);
    }
    finish(s);
    return s;
  }

  const home = await step('home', 'https://m.youtube.com/');
  const search = await step('search', 'https://m.youtube.com/results?search_query=mrbeast');
  await step('search2', 'https://m.youtube.com/results?search_query=best+vpn+2026', { scrolls: 2 });

  // In-app navigation: open the first result by touch, to see how the next page's data arrives.
  begin();
  const spa = { url: 'tap first result on search2' };
  report.steps.spaWatch = spa;
  try {
    await page.evaluate(() => window.scrollTo(0, 0));
    await settle(500);
    const link = page.locator('a[href^="/watch"]').first();
    spa.href = await link.getAttribute('href', { timeout: 5000 });
    await link.tap({ timeout: 8000 });
    await settle(9000);
    spa.finalUrl = page.url();
    await shot('spaWatch');
    spa.dom = await page.evaluate(collect, []);
  } catch (e) { spa.error = String((e && e.stack) || e).slice(0, 500); }
  finish(spa);

  await step('watch', 'https://m.youtube.com/watch?v=dQw4w9WgXcQ', { tapVideo: true, domBeforeScroll: false, settle: 9000 });
  const firstWatch = (search.dom && search.dom.links.watch[0]) || (home.dom && home.dom.links.watch[0]);
  if (firstWatch) await step('watch2', 'https://m.youtube.com' + firstWatch, { tapVideo: true, settle: 9000, scrolls: 2 });
  const firstShort = (search.dom && search.dom.links.shorts.find((h) => /\/shorts\/[\w-]{6,}/.test(h || '')));
  await step('shorts', firstShort ? 'https://m.youtube.com' + firstShort : 'https://m.youtube.com/shorts/', { scrolls: 0, settle: 8000 });
  await step('channel', 'https://m.youtube.com/@MrBeast', { scrolls: 2 });
  await step('channelShorts', 'https://m.youtube.com/@MrBeast/shorts', { scrolls: 1 });

  await browser.close();
  return report;
}

await fs.mkdir(OUT, { recursive: true });
const only = process.argv[2];
const engines = [['webkit', webkit], ['chromium', chromium]].filter(([n]) => !only || n === only);
for (const [name, type] of engines) {
  const started = Date.now();
  let report;
  try {
    report = await probe(type, name);
  } catch (e) {
    report = { browser: name, fatal: String((e && e.stack) || e).slice(0, 900) };
  }
  report.seconds = Math.round((Date.now() - started) / 1000);
  await fs.writeFile(path.join(OUT, `${name}.json`), JSON.stringify(report, null, 1));
  const { steps, ...head } = report;
  emit(`${name}/head`, head);
  for (const [key, value] of Object.entries(steps || {})) emit(`${name}/${key}`, value);
}
console.log('@@RECON-DONE');
