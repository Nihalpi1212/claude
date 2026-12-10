// The engine against the real m.youtube.com, in a phone-sized Chromium.
//
//   npm run live
//
// What it shows that the stand-in site (engine/test) cannot: that today's real pages still
// work when the engine rewrites their data, and that today's real Shorts are all found.
// What it cannot show: real ads. YouTube serves none to a signed-out automated browser, so the
// check adds ad entries of the documented shape to a real response on its way in, and looks at
// what the page then receives.
//
// YouTube limits automated visitors by address. When it answers with a block page the check
// says so and ends as "inconclusive" (exit code 2), which is not a failure of the engine.
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium, devices } from 'playwright';
import { engineWith } from '../test/load.mjs';

const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), 'out');
const QUERY = process.env.LONGFORM_QUERY || 'cooking';
const CHANNEL = process.env.LONGFORM_CHANNEL || '/@NASA';
// A search whose videos' own pages often carry a Shorts shelf.
const SHORTS_QUERY = process.env.LONGFORM_SHORTS_QUERY || 'multi do challenge';
// A video to open as the third one, by its id: to look again at one that went wrong.
const VIDEO = process.env.LONGFORM_VIDEO || '';
const SETTINGS = { host: 'app', blockAds: true, hideShorts: true, backgroundPlay: true, pipButton: true, autoPip: false, debug: false, expose: true };

// Runs before the engine: the app's message channel, a list of what the browser objected to,
// and a recorder for the watch page's response as it arrives from the network.
const BEFORE = `
window.__posted = [];
window.__violations = [];
window.__raw = [];
document.addEventListener('securitypolicyviolation', function (event) {
  window.__violations.push(event.violatedDirective + ' ' + event.sourceFile + ':' + event.lineNumber);
});
try {
  Object.defineProperty(window, 'webkit', { configurable: true, value: { messageHandlers: { longform: {
    postMessage: function (message) { window.__posted.push(JSON.parse(JSON.stringify(message))); }
  } } } });
} catch (error) {}
(function () {
  var nativeFetch = window.fetch;
  window.fetch = function (input) {
    var promise = nativeFetch.apply(this, arguments);
    var url = typeof input === 'string' ? input : (input && input.url) || '';
    if (!/\\/youtubei\\/v1\\/get_watch/.test(url)) return promise;
    var started = performance.now();
    return promise.then(function (response) {
      var entry = { status: response.status, headersAt: Math.round(performance.now() - started), chunks: [], text: '' };
      window.__raw.push(entry);
      try {
        var reader = response.clone().body.getReader();
        var decoder = new TextDecoder();
        (function pump() {
          reader.read().then(function (step) {
            if (step.done) { entry.doneAt = Math.round(performance.now() - started); return; }
            entry.chunks.push([Math.round(performance.now() - started), step.value.length]);
            entry.text += decoder.decode(step.value, { stream: true });
            pump();
          }, function () { entry.failed = true; });
        })();
      } catch (error) { entry.failed = String(error); }
      return response;
    });
  };
  var nativeOpen = XMLHttpRequest.prototype.open;
  var nativeText = Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype, 'responseText').get;
  window.__rawPages = [];
  XMLHttpRequest.prototype.open = function (method, url) {
    if (/[?&]pbj=1/.test(String(url))) {
      var entry = { url: String(url), text: '' };
      window.__rawPages.push(entry);
      this.addEventListener('loadend', function () { try { entry.text = nativeText.call(this); } catch (error) { entry.failed = String(error); } });
    }
    return nativeOpen.apply(this, arguments);
  };
})();
`;

// Runs after the engine: what the page itself is handed.
const AFTER = `
window.__handed = [];
(function () {
  var engineFetch = window.fetch;
  window.fetch = function (input) {
    var promise = engineFetch.apply(this, arguments);
    var url = typeof input === 'string' ? input : (input && input.url) || '';
    if (!/\\/youtubei\\/v1\\/get_watch/.test(url)) return promise;
    return promise.then(function (response) {
      var entry = { status: response.status, type: response.type, url: response.url, contentType: response.headers.get('content-type') };
      window.__handed.push(entry);
      response.clone().text().then(function (text) { entry.text = text; }, function () { entry.failed = true; });
      return response;
    });
  };
  var engineOpen = XMLHttpRequest.prototype.open;
  window.__handedPages = [];
  XMLHttpRequest.prototype.open = function (method, url) {
    if (/[?&]pbj=1/.test(String(url))) {
      var entry = { url: String(url), text: '' };
      window.__handedPages.push(entry);
      this.addEventListener('loadend', function () { try { entry.text = this.responseText; entry.status = this.status; } catch (error) { entry.failed = String(error); } });
    }
    return engineOpen.apply(this, arguments);
  };
})();
`;

const results = [];
function check(name, ok, detail) {
  results.push({ name, ok: !!ok, detail });
  console.log((ok ? '  ok   ' : '  FAIL ') + name + (detail === undefined ? '' : '  ' + (typeof detail === 'string' ? detail : JSON.stringify(detail))));
}
function info(name, detail) {
  results.push({ name, info: true, detail });
  console.log('  info ' + name + '  ' + (typeof detail === 'string' ? detail : JSON.stringify(detail)));
}

// In the page: what of Shorts and ads is there, and what of it can be seen.
function census() {
  const seen = (element) => {
    const box = element.getBoundingClientRect();
    return box.width > 0 && box.height > 0 && getComputedStyle(element).visibility !== 'hidden';
  };
  const count = (selector) => {
    const all = [...document.querySelectorAll(selector)];
    return { all: all.length, visible: all.filter(seen).length };
  };
  return {
    url: location.pathname + location.search,
    title: document.title,
    shortsLockups: count('ytm-shorts-lockup-view-model, ytm-shorts-lockup-view-model-v2'),
    shortsShelves: count('ytm-reel-shelf-renderer, grid-shelf-view-model'),
    shortsLinks: count('a[href^="/shorts"]'),
    shortsTab: count('yt-tab-shape[tab-title="Shorts"]'),
    shortsPivot: count('ytm-pivot-bar-item-renderer:has(.pivot-shorts)'),
    pivotItems: count('ytm-pivot-bar-item-renderer'),
    adElements: count('ad-slot-renderer, ytm-promoted-video-renderer, ytm-companion-ad-renderer'),
    videos: count('ytm-video-with-context-renderer, ytm-compact-video-renderer, ytm-rich-item-renderer, yt-lockup-view-model'),
    watchPage: !!document.querySelector('ytm-watch'),
    shortsPage: !!document.querySelector('shorts-page'),
    height: document.documentElement.scrollHeight,
  };
}

const engineState = (page) => page.evaluate(() => ({
  version: window.__longform && window.__longform.version,
  counters: window.__longform ? { ...window.__longform.counters } : null,
  notes: window.__longform ? [...window.__longform.notes] : null,
  violations: window.__violations,
  ready: window.__posted.filter((message) => message.type === 'ready').length,
}));

const appNavigate = (page, href) => page.evaluate((to) => {
  window.dispatchEvent(new CustomEvent('navigate', { detail: { href: to } }));
}, href);

// Ads of the shape ad blockers document, and a Shorts shelf, added to a real watch response:
// to every player response in it, and to every list of what is shown under the player.
function withAdsAndShorts(text) {
  const separator = text.includes('},\r\n{') ? ',\r\n' : text.includes('},\n{') ? ',\n' : ',';
  const data = JSON.parse(text);
  const added = { ads: 0, shorts: 0, shape: Array.isArray(data) ? 'list of ' + data.length : 'object with ' + Object.keys(data).slice(0, 12).join(',') };
  const reel = (id) => ({
    commandMetadata: { webCommandMetadata: { url: '/shorts/' + id, webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
    reelWatchEndpoint: { videoId: id },
  });
  const visit = (value, depth) => {
    if (!value || typeof value !== 'object' || depth > 12) return;
    if (Array.isArray(value)) {
      for (const item of value) visit(item, depth + 1);
      return;
    }
    const player = value.playerResponse;
    if (player && typeof player === 'object' && player.playabilityStatus) {
      player.adPlacements = [{ adPlacementRenderer: { config: { adPlacementConfig: { kind: 'AD_PLACEMENT_KIND_START' } }, renderer: { clientForecastingAdRenderer: {} } } }];
      player.playerAds = [{ playerLegacyDesktopWatchAdsRenderer: { showCompanion: true } }];
      player.adSlots = [{ adSlotRenderer: { adSlotMetadata: { slotType: 'SLOT_TYPE_PLAYER_BYTES' } } }];
      added.ads += 3;
    }
    const results = value.singleColumnWatchNextResults && value.singleColumnWatchNextResults.results && value.singleColumnWatchNextResults.results.results;
    if (results && Array.isArray(results.contents)) {
      results.contents.push({ itemSectionRenderer: { contents: [{ adSlotRenderer: { adSlotMetadata: { slotType: 'SLOT_TYPE_IN_FEED' } } }] } });
      results.contents.push({ itemSectionRenderer: { contents: [{ reelShelfRenderer: { title: { runs: [{ text: 'Shorts' }] }, items: [
        { shortsLockupViewModel: { entityId: 'shorts-shelf-item-1', onTap: { innertubeCommand: reel('K1hX54cdhA8') } } },
      ] } }] } });
      added.ads += 1;
      added.shorts += 1;
    }
    for (const key of Object.keys(value)) {
      if (key !== 'playerResponse' && key !== 'singleColumnWatchNextResults') visit(value[key], depth + 1);
    }
  };
  visit(data, 0);
  const out = Array.isArray(data) ? '[' + data.map((part) => JSON.stringify(part)).join(separator) + ']' : JSON.stringify(data);
  return { text: out, added };
}

// What a response holds of ads and Shorts, and where. Worked out here and not in the page: in
// the page JSON.parse is the engine's too, and would hide what the text holds.
//
// Only the names of properties count. YouTube also sends the bare names, as text, in a list of
// the page parts it wants loaded early ("preloadMessageNames"), and that list holds no content.
const AD_NAMES = ['adPlacements', 'playerAds', 'adSlots', 'adSlotRenderer'];
const SHORTS_NAMES = ['reelShelfRenderer', 'shortsLockupViewModel', 'reelItemRenderer'];
function wordsOf(text) {
  const out = { bytes: text ? text.length : 0, parts: text ? text.split('},\r\n{').length : 0, parses: false, ads: 0, shorts: 0, where: [] };
  let data;
  try {
    data = JSON.parse(text);
    out.parses = !!data && typeof data === 'object';
  } catch (error) {
    return out;
  }
  const walk = (value, at, depth) => {
    if (!value || typeof value !== 'object' || depth > 150) return;
    for (const key of Object.keys(value)) {
      const here = Array.isArray(value) ? at + '[' + key + ']' : at + '.' + key;
      const ad = AD_NAMES.includes(key);
      if (ad || SHORTS_NAMES.includes(key)) {
        out[ad ? 'ads' : 'shorts']++;
        if (out.where.length < 6) out.where.push(here);
      }
      walk(value[key], here, depth + 1);
    }
  };
  walk(data, '', 0);
  return out;
}
const clean = (words) => !!words && words.parses && words.ads === 0 && words.shorts === 0;
const brief = (words) => words && { bytes: words.bytes, parts: words.parts, parses: words.parses, ads: words.ads, shorts: words.shorts, where: words.where.slice(0, 3) };
const videoOf = (address) => new URLSearchParams(String(address).split('?')[1] || '').get('v');
const pathOf = (address) => String(address).split('?')[0];

async function main() {
  await fs.mkdir(OUT, { recursive: true });
  const proxy = process.env.HTTPS_PROXY || process.env.https_proxy;
  const browser = await chromium.launch(proxy ? { proxy: { server: proxy } } : {});
  const device = devices['iPhone 15'] || devices['iPhone 14'];
  const context = await browser.newContext({ ...device, locale: 'en-US', timezoneId: 'America/Los_Angeles' });
  await context.addInitScript({ content: BEFORE });
  await context.addInitScript({ content: engineWith(SETTINGS) });
  await context.addInitScript({ content: AFTER });
  const page = await context.newPage();
  const pageErrors = [];
  page.on('pageerror', (error) => { if (pageErrors.length < 20) pageErrors.push(String(error && error.message).slice(0, 200)); });
  const shot = (name) => page.screenshot({ path: path.join(OUT, name + '.png') }).catch(() => {});
  // The responses themselves, to read after a failure.
  const keep = (name, text) => (typeof text === 'string' ? fs.writeFile(path.join(OUT, name), text).catch(() => {}) : null);
  let inconclusive = '';

  try {
    // ---- A search page, loaded by address
    console.log('Search results for "' + QUERY + '"');
    const response = await page.goto('https://m.youtube.com/results?search_query=' + encodeURIComponent(QUERY), { waitUntil: 'domcontentloaded', timeout: 60000 });
    await page.waitForTimeout(7000);
    const first = await page.evaluate(census);
    if (!response || response.status() !== 200 || first.videos.all === 0) {
      inconclusive = 'YouTube did not serve the search page (status ' + (response && response.status()) + ', title "' + first.title + '")';
      throw new Error(inconclusive);
    }
    let engine = await engineState(page);
    check('the engine started and reported to the app', engine.version && engine.ready === 1, engine.version);
    check('Shorts were removed from the page\'s data', engine.counters['Shorts removed'] > 0, engine.counters);
    check('no Shorts can be seen', first.shortsLockups.visible + first.shortsShelves.visible + first.shortsLinks.visible === 0,
      { lockups: first.shortsLockups, shelves: first.shortsShelves, links: first.shortsLinks });
    check('videos are still listed', first.videos.visible >= 3, first.videos);
    await shot('1-search');

    // ---- More results, fetched as the page is scrolled
    for (let i = 0; i < 4; i++) {
      await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
      await page.waitForTimeout(1800);
    }
    const scrolled = await page.evaluate(census);
    check('scrolling still brings more results', scrolled.height > first.height && scrolled.videos.all > first.videos.all,
      { height: [first.height, scrolled.height], videos: [first.videos.all, scrolled.videos.all] });
    check('no Shorts can be seen after scrolling', scrolled.shortsLockups.visible + scrolled.shortsShelves.visible + scrolled.shortsLinks.visible === 0,
      { lockups: scrolled.shortsLockups, shelves: scrolled.shortsShelves, links: scrolled.shortsLinks });

    // ---- A video, opened by tapping it. The watch page's data arrives as a stream.
    console.log('A video, tapped');
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(500);
    await page.locator('ytm-video-with-context-renderer a[href^="/watch"]').first().tap({ timeout: 8000 });
    await page.waitForTimeout(9000);
    const watch = await page.evaluate(census);
    check('the video opened in the normal player', watch.watchPage && watch.url.startsWith('/watch'), watch.url);
    const timing = await page.evaluate(() => window.__raw.map((entry) => ({
      status: entry.status, headersAt: entry.headersAt, firstChunkAt: entry.chunks.length ? entry.chunks[0][0] : null,
      doneAt: entry.doneAt, chunks: entry.chunks.length, bytes: entry.text.length,
      // When the first of the two parts (the player's) was complete.
      firstPartAt: (() => {
        const end = entry.text.indexOf(',\r\n');
        if (end < 0) return null;
        let total = 0;
        for (const [at, size] of entry.chunks) { total += size; if (total >= end) return at; }
        return null;
      })(),
    })));
    info('how the watch response arrived (ms after the request)', timing);
    const button = await page.evaluate(() => {
      const b = document.getElementById('longform-pip');
      if (!b) return null;
      const box = b.getBoundingClientRect();
      return { parent: b.parentNode.className || b.parentNode.id, floating: b.classList.contains('longform-floating'), box: [Math.round(box.x), Math.round(box.y), Math.round(box.width), Math.round(box.height)] };
    });
    check('the picture in picture button is on the watch page', !!button, button);
    await shot('2-watch');
    await page.locator('#player-container-id').tap({ timeout: 5000 }).catch(() => {});
    await page.waitForTimeout(600);
    await shot('3-watch-controls');

    // ---- Another video, tapped, with ads and a Shorts shelf added to its data on the way in.
    // A tap makes the page ask for the watch response, which arrives as a stream of parts.
    console.log('Another video, tapped, with ads and Shorts added to the real response');
    const injected = [];
    const addTo = async (route) => {
      try {
        const real = await route.fetch();
        const out = withAdsAndShorts(await real.text());
        injected.push(out.added);
        await route.fulfill({ response: real, body: out.text });
      } catch (error) {
        injected.push({ error: String(error).slice(0, 200) });
        await route.continue().catch(() => {});
      }
    };
    await context.route('**/youtubei/v1/get_watch**', addTo);
    let before = await engineState(page);
    const handedBefore = await page.evaluate(() => window.__handed.length);
    const related = page.locator('ytm-watch a[href^="/watch?v="]').first();
    const relatedTo = await related.getAttribute('href', { timeout: 8000 });
    await related.tap({ timeout: 8000 });
    await page.waitForTimeout(9000);
    await context.unroute('**/youtubei/v1/get_watch**', addTo);
    let after = await engineState(page);
    const second = await page.evaluate(census);
    const streamed = await page.evaluate((from) => {
      const raw = window.__raw[window.__raw.length - 1];
      const handed = window.__handed.slice(from).pop();
      return { fetches: window.__handed.length - from, raw: raw ? raw.text : null,
        handed: handed ? { text: handed.text || '', status: handed.status, type: handed.type, contentType: handed.contentType, url: handed.url } : null };
    }, handedBefore);
    await keep('4-sent-to-the-page.json', streamed.raw);
    await keep('4-handed-to-the-page.json', streamed.handed && streamed.handed.text);
    const stream = { fetches: streamed.fetches, raw: streamed.raw === null ? null : wordsOf(streamed.raw),
      handed: streamed.handed && { ...wordsOf(streamed.handed.text), status: streamed.handed.status, type: streamed.handed.type, contentType: streamed.handed.contentType, url: streamed.handed.url } };
    check('the test did add ads and Shorts to the real response', injected.length > 0 && injected[injected.length - 1].ads >= 4 && stream.raw && stream.raw.ads >= 4 && stream.raw.shorts >= 1,
      { injected, sent: brief(stream.raw) });
    check('the page was handed the response without them', clean(stream.handed), brief(stream.handed));
    check('the response the page was handed still looks like the real one',
      stream.handed && stream.handed.status === 200 && stream.handed.parts === stream.raw.parts && /json/.test(stream.handed.contentType || '') && /get_watch/.test(stream.handed.url || ''),
      stream.handed && { status: stream.handed.status, parts: stream.handed.parts, contentType: stream.handed.contentType, type: stream.handed.type });
    check('the engine counted what it removed',
      (after.counters['Ads removed'] || 0) - (before.counters['Ads removed'] || 0) >= 4 && (after.counters['Shorts removed'] || 0) > (before.counters['Shorts removed'] || 0),
      { before: before.counters, after: after.counters });
    check('the real page accepted the rewritten response and shows the video',
      second.watchPage && videoOf(second.url) === videoOf(relatedTo) && second.videos.all >= 3 && second.title !== watch.title,
      { url: second.url, title: second.title, videos: second.videos });
    check('no ad or Shorts element was made from it', second.adElements.all === 0 && second.shortsShelves.all === 0 && second.shortsLockups.all === 0,
      { ads: second.adElements, shelves: second.shortsShelves, lockups: second.shortsLockups });
    await shot('4-watch-tapped-with-ads-added');

    // ---- A third video, reached by address inside the app. That page comes whole, through
    // XMLHttpRequest, and gets the same additions.
    console.log('A third video, by address, with ads and Shorts added to the real response');
    const isWatchPage = (url) => url.pathname === '/watch' && /(^|&)pbj=1(&|$)/.test(url.search.slice(1));
    const injectedPages = [];
    const addToPage = async (route) => {
      try {
        const real = await route.fetch();
        const out = withAdsAndShorts(await real.text());
        injectedPages.push(out.added);
        await route.fulfill({ response: real, body: out.text });
      } catch (error) {
        injectedPages.push({ error: String(error).slice(0, 200) });
        await route.continue().catch(() => {});
      }
    };
    await context.route(isWatchPage, addToPage);
    before = await engineState(page);
    const pagesBefore = await page.evaluate(() => window.__handedPages.length);
    const third = VIDEO ? '/watch?v=' + VIDEO : await page.evaluate(() => {
      const here = new URLSearchParams(location.search).get('v');
      for (const link of document.querySelectorAll('ytm-watch a[href^="/watch?v="]')) {
        const id = new URLSearchParams(link.getAttribute('href').split('?')[1]).get('v');
        if (id && id !== here) return '/watch?v=' + id;
      }
      return null;
    });
    if (!third) throw new Error('no related video to go to');
    await appNavigate(page, third);
    await page.waitForTimeout(9000);
    await context.unroute(isWatchPage, addToPage);
    after = await engineState(page);
    const thirdCensus = await page.evaluate(census);
    const paged = await page.evaluate((from) => {
      const raw = window.__rawPages[window.__rawPages.length - 1];
      const handed = window.__handedPages.slice(from).pop();
      return { requests: window.__handedPages.length - from, raw: raw ? raw.text : null, handed: handed ? { text: handed.text || '', status: handed.status } : null };
    }, pagesBefore);
    await keep('5-sent-to-the-page.json', paged.raw);
    await keep('5-handed-to-the-page.json', paged.handed && paged.handed.text);
    const whole = { requests: paged.requests, raw: paged.raw === null ? null : wordsOf(paged.raw),
      handed: paged.handed && { ...wordsOf(paged.handed.text), status: paged.handed.status } };
    const added = injectedPages[injectedPages.length - 1];
    if (whole.requests === 0) {
      info('the page did not come through XMLHttpRequest this time, so this path was not exercised', { injectedPages });
    } else if (!added || added.error) {
      // The test asks for the page itself to add to it, and YouTube can answer that request
      // differently from the browser's own (with a document, not with data).
      info('the test could not add ads and Shorts to the page that came through XMLHttpRequest this time, so taking them out of it was not exercised',
        { injectedPages, sent: brief(whole.raw) });
      check('that page was handed over whole', clean(whole.handed) && whole.raw && whole.handed.bytes === whole.raw.bytes, brief(whole.handed));
      check('the real page accepted it and shows the video', thirdCensus.watchPage && videoOf(thirdCensus.url) === videoOf(third) && thirdCensus.videos.all >= 3,
        { url: thirdCensus.url, title: thirdCensus.title, videos: thirdCensus.videos });
      check('no ad or Shorts element was made from that page', thirdCensus.adElements.all === 0 && thirdCensus.shortsShelves.all === 0 && thirdCensus.shortsLockups.all === 0,
        { ads: thirdCensus.adElements, shelves: thirdCensus.shortsShelves, lockups: thirdCensus.shortsLockups });
    } else {
      check('the test did add ads and Shorts to the page that came through XMLHttpRequest', injectedPages.length > 0 && injectedPages[injectedPages.length - 1].ads >= 1 && whole.raw && whole.raw.ads >= 1 && whole.raw.shorts >= 1,
        { injectedPages, sent: brief(whole.raw) });
      check('that page was handed over without them', clean(whole.handed), brief(whole.handed));
      check('the engine counted what it removed from it', (after.counters['Ads removed'] || 0) > (before.counters['Ads removed'] || 0), { before: before.counters, after: after.counters });
      check('the real page accepted it and shows the video', thirdCensus.watchPage && videoOf(thirdCensus.url) === videoOf(third) && thirdCensus.videos.all >= 3,
        { url: thirdCensus.url, title: thirdCensus.title, videos: thirdCensus.videos });
      check('no ad or Shorts element was made from that page', thirdCensus.adElements.all === 0 && thirdCensus.shortsShelves.all === 0 && thirdCensus.shortsLockups.all === 0,
        { ads: thirdCensus.adElements, shelves: thirdCensus.shortsShelves, lockups: thirdCensus.shortsLockups });
    }
    await shot('5-watch-by-address-with-ads-added');

    // ---- Videos whose own pages carry a Shorts shelf. Channels that publish many Shorts get
    // one under their videos; YouTube decides, so this part reports what it met.
    console.log('Videos from a search for "' + SHORTS_QUERY + '", whose pages often carry a real Shorts shelf');
    await appNavigate(page, '/results?search_query=' + encodeURIComponent(SHORTS_QUERY));
    await page.waitForTimeout(6000);
    const candidates = await page.evaluate(() => {
      if (location.pathname !== '/results') return [];
      let links = document.querySelectorAll('ytm-search a[href^="/watch?v="]');
      if (!links.length) links = document.querySelectorAll('ytm-video-with-context-renderer a[href^="/watch?v="]');
      return [...new Set([...links].map((link) => new URLSearchParams(link.getAttribute('href').split('?')[1]).get('v')))].slice(0, 3);
    });
    const fetchesBefore = await page.evaluate(() => window.__raw.length);
    const shelfPages = [];
    for (const id of candidates) {
      // As a tap does it: a navigation that carries the video's command.
      await page.evaluate((video) => window.dispatchEvent(new CustomEvent('navigate', { detail: { href: '/watch?v=' + video, endpoint: {
        commandMetadata: { webCommandMetadata: { url: '/watch?v=' + video, webPageType: 'WEB_PAGE_TYPE_WATCH', rootVe: 3832 } }, watchEndpoint: { videoId: video } } } })), id);
      await page.waitForTimeout(6500);
      shelfPages.push(await page.evaluate(census));
    }
    const shelfResponses = await page.evaluate((from) => window.__raw.slice(from).map((entry, i) => ({ sent: entry.text, handed: (window.__handed[from + i] || {}).text || '' })), fetchesBefore);
    const shelves = shelfResponses.map((pair) => ({ sent: wordsOf(pair.sent), handed: wordsOf(pair.handed) }));
    const withShelf = shelves.filter((pair) => pair.sent.shorts > 0);
    info('real watch pages opened, and how many of them were sent Shorts', { opened: shelves.length, withShorts: withShelf.length, shortsEntriesSent: shelves.map((pair) => pair.sent.shorts) });
    if (withShelf.length) {
      check('real Shorts shelves were taken out of the watch pages that had them', withShelf.every((pair) => clean(pair.handed)),
        withShelf.map((pair) => ({ sent: brief(pair.sent), handed: brief(pair.handed) })));
    }
    check('those pages opened, and none shows a Shorts shelf',
      shelfPages.length > 0 && shelfPages.every((seen) => seen.watchPage && seen.videos.all >= 3 && seen.shortsShelves.all === 0 && seen.shortsLockups.all === 0),
      shelfPages.map((seen) => ({ url: seen.url, videos: seen.videos.all, shelves: seen.shortsShelves.all, lockups: seen.shortsLockups.all })));
    await shot('6-watch-from-a-channel-with-shorts');

    // ---- A link into the Shorts player
    console.log('A link to a Short');
    await page.evaluate(() => {
      window.dispatchEvent(new CustomEvent('navigate', { detail: { href: '/shorts/K1hX54cdhA8', endpoint: {
        commandMetadata: { webCommandMetadata: { url: '/shorts/K1hX54cdhA8', webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
        reelWatchEndpoint: { videoId: 'K1hX54cdhA8' } } } }));
    });
    await page.waitForTimeout(8000);
    const short = await page.evaluate(census);
    check('a Short opens in the normal player', pathOf(short.url) === '/watch' && videoOf(short.url) === 'K1hX54cdhA8' && short.watchPage && !short.shortsPage,
      { url: short.url, watch: short.watchPage, shortsPage: short.shortsPage });
    await shot('7-short-as-watch');

    // ---- A channel, reached by address inside the app (the page comes through XMLHttpRequest)
    console.log('A channel');
    await appNavigate(page, CHANNEL);
    await page.waitForTimeout(7000);
    const channel = await page.evaluate(() => ({ tabs: [...document.querySelectorAll('yt-tab-shape')].map((tab) => (tab.getAttribute('tab-title') || '').trim()) }));
    const channelCensus = await page.evaluate(census);
    check('the channel has its tabs, without a Shorts tab', channel.tabs.length >= 2 && !channel.tabs.includes('Shorts') && channelCensus.shortsTab.visible === 0, channel.tabs);
    check('no Shorts can be seen on the channel', channelCensus.shortsLockups.visible + channelCensus.shortsShelves.visible + channelCensus.shortsLinks.visible === 0,
      { lockups: channelCensus.shortsLockups, shelves: channelCensus.shortsShelves, links: channelCensus.shortsLinks });
    await shot('8-channel');
    await appNavigate(page, CHANNEL + '/shorts');
    await page.waitForTimeout(6000);
    const shortsTab = await page.evaluate(census);
    check('the address of a channel\'s Shorts tab leads to its videos', pathOf(shortsTab.url) === CHANNEL + '/videos', shortsTab.url);

    // ---- Home
    console.log('Home');
    await appNavigate(page, '/');
    await page.waitForTimeout(6000);
    const home = await page.evaluate(census);
    check('the bar at the bottom has no Shorts button', home.pivotItems.visible >= 2 && home.shortsPivot.visible === 0, { items: home.pivotItems, shorts: home.shortsPivot });
    await shot('9-home');

    // ---- All the way through
    const every = await page.evaluate(() => ({
      fetched: window.__raw.map((entry, i) => ({ sent: entry.text, handed: (window.__handed[i] || {}).text || '' })),
      paged: window.__rawPages.map((entry, i) => ({ sent: entry.text, handed: (window.__handedPages[i] || {}).text || '' })),
    }));
    const pairs = [...every.fetched, ...every.paged].filter((pair) => pair.sent).map((pair) => ({ sent: wordsOf(pair.sent), handed: wordsOf(pair.handed) }));
    check('no page of the whole run was handed an ad or a Short', pairs.length > 0 && pairs.every((pair) => !pair.sent.parses || clean(pair.handed)),
      { responses: pairs.length, adsSent: pairs.reduce((sum, pair) => sum + pair.sent.ads, 0), shortsSent: pairs.reduce((sum, pair) => sum + pair.sent.shorts, 0),
        adsHanded: pairs.reduce((sum, pair) => sum + pair.handed.ads, 0), shortsHanded: pairs.reduce((sum, pair) => sum + pair.handed.shorts, 0) });
    engine = await engineState(page);
    check('no part of the engine failed', engine.counters && engine.counters.Errors === undefined, { counters: engine.counters, notes: engine.notes });
    check('nothing the site\'s rules forbid was done', engine.violations.length === 0, engine.violations);
    info('errors the page itself raised', pageErrors);
  } catch (error) {
    if (!inconclusive) check('the check ran to its end', false, String((error && error.stack) || error).slice(0, 600));
    await shot('failure');
  } finally {
    await fs.writeFile(path.join(OUT, 'report.json'), JSON.stringify({ at: new Date().toISOString(), query: QUERY, channel: CHANNEL, inconclusive, results }, null, 1));
    await browser.close();
  }

  const failed = results.filter((result) => !result.info && !result.ok);
  if (inconclusive) {
    console.log('\nInconclusive: ' + inconclusive);
    process.exitCode = 2;
  } else if (failed.length) {
    console.log('\n' + failed.length + ' of ' + results.filter((result) => !result.info).length + ' checks failed. Report and screenshots: ' + OUT);
    process.exitCode = 1;
  } else {
    console.log('\nAll ' + results.filter((result) => !result.info).length + ' checks passed. Report and screenshots: ' + OUT);
  }
}

await main();
