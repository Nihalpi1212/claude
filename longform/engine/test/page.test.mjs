// The engine in a real browser, against a stand-in for the mobile site (see standin.mjs).
// Nothing here touches the network: every request is answered by this file.
//
// Which browsers: LONGFORM_BROWSERS=chromium,webkit (default: chromium). WebKit is the engine of
// Safari and of the app's web view, so CI runs both.
import test from 'node:test';
import assert from 'node:assert/strict';
import { engineWith } from './load.mjs';
import * as site from './standin.mjs';

let playwright = null;
try {
  playwright = await import('playwright');
} catch (error) {
  playwright = null;
}

const wanted = (process.env.LONGFORM_BROWSERS || 'chromium').split(',').map((name) => name.trim()).filter(Boolean);
const HOME = 'https://m.youtube.com/';
const WATCH = 'https://m.youtube.com/watch?v=abcdefghijk';
const APP = { host: 'app', blockAds: true, hideShorts: true, backgroundPlay: true, pipButton: true, autoPip: false, debug: false, expose: true };

// Runs before the engine: the app's message channel, and a record of what the browser objected to.
const BEFORE = `
window.__posted = [];
window.__violations = [];
document.addEventListener('securitypolicyviolation', function (event) {
  window.__violations.push(event.violatedDirective + ' ' + event.sourceFile + ':' + event.lineNumber);
});
try {
  Object.defineProperty(window, 'webkit', { configurable: true, value: { messageHandlers: { longform: {
    postMessage: function (message) { window.__posted.push(JSON.parse(JSON.stringify(message))); }
  } } } });
} catch (error) {}
`;

for (const name of wanted) {
  const type = playwright && playwright[name];
  let browser = null;
  let launchError = null;
  if (type) {
    try {
      browser = await type.launch();
    } catch (error) {
      launchError = error;
    }
  }
  // On a developer's machine a missing browser skips these tests. In CI it fails them.
  const skip = !browser && !process.env.CI ? `no ${name} to run (${String((launchError && launchError.message) || 'playwright is not installed').split('\n')[0]})` : false;

  /** A page with the engine injected the way the app does it: at document start, settings filled in. */
  async function open(url, settings, extra, landsOn) {
    assert.ok(browser, `${name} did not start: ${launchError && launchError.message}`);
    const context = await browser.newContext({ viewport: { width: 390, height: 700 }, hasTouch: true });
    const errors = [];
    await context.route('**/*', async (route) => {
      const answer = site.respond(route.request().url());
      if (!answer) return route.fulfill({ status: 404, contentType: 'text/plain', body: 'not found' });
      return route.fulfill({ status: 200, ...answer });
    });
    await context.addInitScript({ content: BEFORE });
    if (extra) await context.addInitScript({ content: extra });
    if (settings) await context.addInitScript({ content: engineWith(settings) });
    const page = await context.newPage();
    page.on('pageerror', (error) => errors.push(String(error && error.message)));
    try {
      await page.goto(url, { waitUntil: 'load' });
    } catch (error) {
      // Leaving a Shorts address cuts the first navigation short. That is the point of it.
      if (!landsOn || !/interrupted|aborted/i.test(String(error && error.message))) throw error;
    }
    if (landsOn) await page.waitForURL(landsOn, { timeout: 15000 });
    await page.waitForFunction(() => window.__seen && (window.__seen.done || window.__seen.error), null, { timeout: 15000 });
    return { page, context, errors };
  }

  const seen = (page) => page.evaluate(() => window.__seen);
  const shown = (page, selector) => page.evaluate((s) => {
    const element = document.querySelector(s);
    return !!element && getComputedStyle(element).display !== 'none';
  }, selector);

  test(`${name}: every way the page takes its data gives it data without ads or Shorts`, { skip }, async () => {
    const { page, context, errors } = await open(HOME, APP);
    try {
      const got = await seen(page);
      assert.equal(got.error, undefined);

      // fetch, read as text and parsed by the page.
      assert.deepEqual(Object.keys(got.player).sort(), ['adBreakHeartbeatParams', 'playabilityStatus', 'responseContext', 'streamingData', 'videoDetails']);
      assert.deepEqual(got.player.streamingData, site.playerResponse.streamingData);

      // fetch, read as a stream: the watch page's two parts, still on two lines.
      const lines = got.watchText.split(',\r\n');
      assert.equal(lines.length, 2);
      const parts = JSON.parse(got.watchText);
      assert.equal(parts.length, 2);
      assert.equal('adPlacements' in parts[0].playerResponse || 'playerAds' in parts[0].playerResponse || 'adSlots' in parts[0].playerResponse, false);
      const next = parts[1].watchNextResponse.contents.singleColumnWatchNextResults.results.results.contents;
      assert.equal(next.length, 1, 'the section that held only an ad is gone');
      assert.deepEqual(next[0].itemSectionRenderer.contents.map((item) => item.videoWithContextRenderer.videoId), ['next1', 'next2']);

      // fetch with a Request object, read with json(). The new response looks like the old one.
      const items = got.search.onResponseReceivedCommands[0].appendContinuationItemsAction.continuationItems;
      assert.deepEqual(items[0].itemSectionRenderer.contents.map((item) => item.videoWithContextRenderer.videoId), ['found1', 'found2']);
      assert.ok(items[1].continuationItemRenderer);
      assert.deepEqual(got.searchMeta, {
        ok: true, status: 200, url: 'https://m.youtube.com/youtubei/v1/search?prettyPrint=false', type: 'basic', redirected: false,
        // As this browser delivers it for a response the engine did not touch.
        contentType: got.otherType,
      });
      assert.match(got.otherType, /^application\/json/);

      // The bottom bar.
      assert.deepEqual(got.guide.items[0].pivotBarRenderer.items.map((item) => item.pivotBarItemRenderer.pivotIdentifier), ['FEwhat_to_watch', 'FElibrary']);

      // XMLHttpRequest: nothing handed out in pieces, then the pruned whole.
      assert.ok(got.pbjPartial === undefined || got.pbjPartial === '');
      assert.deepEqual(got.pbj.response.contents.singleColumnBrowseResultsRenderer.tabs.map((t) => t.tabRenderer.title), ['Home', 'Videos']);
      assert.equal(got.pbj.page, 'browse');
      assert.equal(got.pbjSame, true);

      // The page's first data, set as text and parsed by the page, and the first player response.
      const initial = await page.evaluate(() => ({ data: window.ytInitialData, player: window.ytInitialPlayerResponse }));
      const grid = initial.data.contents.singleColumnBrowseResultsRenderer.tabs[0].tabRenderer.content.richGridRenderer.contents;
      assert.deepEqual(grid.map((cell) => cell.richItemRenderer.content.videoWithContextRenderer.videoId), ['home1', 'home2']);
      assert.equal('adPlacements' in initial.player || 'playerAds' in initial.player || 'adSlots' in initial.player, false);
      assert.equal(initial.player.adBreakHeartbeatParams, 'Q0FBJTNE');

      // What is not YouTube's API, and what failed, come through as they were.
      assert.equal(got.other, site.otherText);
      assert.equal(got.missingStatus, 404);

      // Nothing the site's rules forbid was done, and nothing threw.
      assert.deepEqual(await page.evaluate(() => window.__violations), []);
      assert.deepEqual(errors, []);

      const report = await page.evaluate(() => window.__longform.counters);
      assert.ok(report['Ads removed'] >= 10, JSON.stringify(report));
      assert.ok(report['Shorts removed'] >= 8, JSON.stringify(report));
      assert.equal(report.Errors, undefined);
    } finally {
      await context.close();
    }
  });

  // A response that arrives in pieces, the last of them only when the test says so. Runs before
  // the engine, in the place of the network.
  const IN_PIECES = `
    window.__slow = { open: false, waiting: null, sent: 0, cancelled: false };
    window.__slow.release = function () {
      window.__slow.open = true;
      var waiting = window.__slow.waiting;
      window.__slow.waiting = null;
      if (waiting) waiting();
    };
    (function () {
      var nativeFetch = window.fetch;
      window.fetch = function (input) {
        var url = typeof input === 'string' ? input : input.url;
        if (!/[?&]pieces=1/.test(url)) return nativeFetch.apply(this, arguments);
        var encoder = new TextEncoder();
        var pieces = window.__slow.pieces.slice();
        var gate = window.__slow.gate;
        var stopped = false;
        var body = new ReadableStream({
          start: function (controller) {
            var at = 0;
            (function step() {
              if (stopped) return;
              if (at >= pieces.length) { controller.close(); return; }
              if (at === gate && !window.__slow.open) { window.__slow.waiting = step; return; }
              controller.enqueue(encoder.encode(pieces[at++]));
              window.__slow.sent = at;
              setTimeout(step, 5);
            })();
          },
          cancel: function () { stopped = true; window.__slow.cancelled = true; }
        });
        return Promise.resolve(new Response(body, { status: 200, headers: { 'content-type': 'application/json; charset=UTF-8' } }));
      };
    })();
  `;
  // In the page: reads the response until `enough` says so or a read takes too long.
  const READ = `
    window.__read = async function (reader, enough) {
      var decoder = new TextDecoder();
      var text = '';
      for (;;) {
        var step = await Promise.race([reader.read(), new Promise(function (resolve) { setTimeout(function () { resolve({ late: true }); }, 4000); })]);
        if (step.late) return { text: text, late: true };
        if (step.done) return { text: text + decoder.decode(), done: true };
        text += decoder.decode(step.value, { stream: true });
        if (enough && enough(text)) return { text: text };
      }
    };
  `;

  test(`${name}: the watch page gets its first part, pruned, while the second is still on its way`, { skip }, async () => {
    const { page, context, errors } = await open(HOME, APP, IN_PIECES + READ);
    try {
      const [first, second] = site.watchParts.map((part) => JSON.stringify(part));
      const pieces = [' [' + first.slice(0, 500), first.slice(500) + ',\r\n' + second.slice(0, 40), second.slice(40, 700), second.slice(700) + ']'];
      const got = await page.evaluate(async (given) => {
        window.__slow.pieces = given;
        window.__slow.gate = 2;
        const response = await fetch('/youtubei/v1/get_watch?prettyPrint=false&pieces=1', { method: 'POST', body: '{}' });
        const reader = response.body.getReader();
        const early = await window.__read(reader, (text) => text.includes(',\r\n'));
        const sentThen = window.__slow.sent;
        window.__slow.release();
        const rest = await window.__read(reader, null);
        return { early, sentThen, rest, status: response.status, type: response.headers.get('content-type') };
      }, pieces);
      assert.equal(got.early.late, undefined, 'the first part must not wait for the rest of the response');
      assert.equal(got.sentThen, 2, 'read while the network still held the rest back');
      assert.ok(got.early.text.startsWith(' [{'));
      const firstPart = JSON.parse(got.early.text.slice(2, got.early.text.indexOf(',\r\n')));
      assert.deepEqual(Object.keys(firstPart.playerResponse).sort(), ['adBreakHeartbeatParams', 'playabilityStatus', 'responseContext', 'streamingData', 'videoDetails']);
      assert.equal(got.rest.done, true);
      const all = JSON.parse(got.early.text + got.rest.text);
      assert.equal(all.length, 2);
      const next = all[1].watchNextResponse.contents.singleColumnWatchNextResults.results.results.contents;
      assert.deepEqual(next.map((section) => section.itemSectionRenderer.contents.map((item) => item.videoWithContextRenderer.videoId)), [['next1', 'next2']]);
      assert.equal(got.status, 200);
      assert.match(got.type, /^application\/json/);

      // A response that is not a list of parts is pruned when it is complete.
      const whole = await page.evaluate(async (text) => {
        window.__slow.pieces = [text.slice(0, 300), text.slice(300)];
        window.__slow.gate = -1;
        const response = await fetch('/youtubei/v1/get_watch?pieces=1', { method: 'POST', body: '{}' });
        return (await window.__read(response.body.getReader(), null)).text;
      }, JSON.stringify(site.watchParts[0]));
      assert.equal('adPlacements' in JSON.parse(whole).playerResponse, false);

      // Text that is not what was expected goes through as it came.
      const odd = await page.evaluate(async () => {
        window.__slow.pieces = ['[{"reelWatchEndpoint": tr', 'uncated'];
        window.__slow.gate = -1;
        const response = await fetch('/youtubei/v1/get_watch?pieces=1', { method: 'POST', body: '{}' });
        return response.text();
      });
      assert.equal(odd, '[{"reelWatchEndpoint": truncated');

      // The page giving up on the response is passed on to the network.
      const cancelled = await page.evaluate(async (given) => {
        window.__slow.pieces = given;
        window.__slow.gate = 2;
        window.__slow.open = false;
        window.__slow.cancelled = false;
        const response = await fetch('/youtubei/v1/get_watch?pieces=1', { method: 'POST', body: '{}' });
        const reader = response.body.getReader();
        await reader.read();
        await reader.cancel('gone');
        await new Promise((resolve) => setTimeout(resolve, 50));
        return window.__slow.cancelled;
      }, pieces);
      assert.equal(cancelled, true);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test(`${name}: what still reaches the page as an element is hidden`, { skip }, async () => {
    const { page, context } = await open(HOME, APP);
    try {
      for (const hidden of ['#short-video', '#short-shelf', '#ad', '#reel-section', '#pivot-shorts', '#open-app', '#voice']) {
        assert.equal(await shown(page, hidden), false, hidden);
      }
      for (const visible of ['#plain-video', '#pivot-home', '#header-bar']) {
        assert.equal(await shown(page, visible), true, visible);
      }
    } finally {
      await context.close();
    }
  });

  test(`${name}: the page is never told it is hidden`, { skip }, async () => {
    const { page, context } = await open(HOME, APP);
    try {
      const state = await page.evaluate(() => {
        document.dispatchEvent(new Event('visibilitychange'));
        return { hidden: document.hidden, state: document.visibilityState, heard: window.__seen.visibility };
      });
      assert.deepEqual(state, { hidden: false, state: 'visible', heard: 0 });
    } finally {
      await context.close();
    }
  });

  test(`${name}: every way into Shorts leads to the normal player`, { skip }, async () => {
    const { page, context } = await open(HOME, APP);
    try {
      // The site's router announces a navigation and reads the answer back from the same object.
      const routed = await page.evaluate(() => {
        const detail = {
          href: '/shorts/abcdefghijk',
          Ud: 37414,
          endpoint: {
            clickTrackingParams: 'ctp',
            commandMetadata: { webCommandMetadata: { url: '/shorts/abcdefghijk', webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
            reelWatchEndpoint: { videoId: 'abcdefghijk' },
          },
        };
        document.dispatchEvent(new CustomEvent('navigate', { detail }));
        const tab = { href: '/@chan/shorts', endpoint: { browseEndpoint: { browseId: 'UC1' } } };
        document.dispatchEvent(new CustomEvent('navigate', { detail: tab }));
        const plain = { href: '/watch?v=found1', endpoint: { watchEndpoint: { videoId: 'found1' } } };
        document.dispatchEvent(new CustomEvent('navigate', { detail: plain }));
        return { detail, tab, plain };
      });
      assert.equal(routed.detail.href, '/watch?v=abcdefghijk');
      assert.equal(routed.detail.Ud, 3832);
      assert.deepEqual(routed.detail.endpoint.watchEndpoint, { videoId: 'abcdefghijk' });
      assert.equal(routed.detail.endpoint.reelWatchEndpoint, undefined);
      assert.equal(routed.detail.endpoint.commandMetadata.webCommandMetadata.webPageType, 'WEB_PAGE_TYPE_WATCH');
      assert.equal(routed.detail.endpoint.clickTrackingParams, 'ctp');
      assert.equal(routed.tab.href, '/@chan/videos');
      assert.equal(routed.tab.endpoint, undefined, 'a command for the Shorts tab must not be followed');
      assert.deepEqual(routed.plain, { href: '/watch?v=found1', endpoint: { watchEndpoint: { videoId: 'found1' } } });

      // A link that is followed as a link.
      const href = await page.evaluate(() => {
        const link = document.createElement('a');
        link.href = '/shorts/abcdefghijk?t=9';
        link.textContent = 'short';
        document.body.appendChild(link);
        link.addEventListener('click', (event) => event.preventDefault());
        link.click();
        return link.getAttribute('href');
      });
      assert.equal(href, '/watch?v=abcdefghijk&t=9');
    } finally {
      await context.close();
    }

    // A Shorts address opened directly.
    const direct = await open('https://m.youtube.com/shorts/abcdefghijk?t=5', APP, null, 'https://m.youtube.com/watch?v=abcdefghijk&t=5');
    try {
      assert.equal(direct.page.url(), 'https://m.youtube.com/watch?v=abcdefghijk&t=5');
    } finally {
      await direct.context.close();
    }

    // A Shorts address reached through the page's history.
    const back = await open(HOME, APP);
    try {
      await back.page.evaluate(() => {
        history.pushState({}, '', '/shorts/abcdefghijk');
        window.dispatchEvent(new PopStateEvent('popstate'));
      });
      await back.page.waitForURL('https://m.youtube.com/watch?v=abcdefghijk', { timeout: 15000 });
      // The video took the Short's place there: the way back leads past it.
      await back.page.goBack();
      assert.equal(back.page.url(), HOME);
    } finally {
      await back.context.close();
    }
  });

  test(`${name}: data the page parses itself is pruned too, and small texts are left alone`, { skip }, async () => {
    const { page, context } = await open(HOME, APP);
    try {
      const parsed = await page.evaluate((text) => JSON.parse(text), JSON.stringify(site.searchResponse));
      const items = parsed.onResponseReceivedCommands[0].appendContinuationItemsAction.continuationItems[0].itemSectionRenderer.contents;
      assert.deepEqual(items.map((item) => item.videoWithContextRenderer.videoId), ['found1', 'found2']);
      const small = await page.evaluate(() => JSON.parse('{"adPlacements":[1],"reviver":"kept"}', (key, value) => value));
      assert.deepEqual(small, { adPlacements: [1], reviver: 'kept' });
      assert.equal(await page.evaluate(() => JSON.parse('7')), 7);
      assert.equal(await page.evaluate(() => { try { JSON.parse('{'); return 'parsed'; } catch (error) { return error.name; } }), 'SyntaxError');
    } finally {
      await context.close();
    }
  });

  // Both ways of asking for picture in picture, recorded. Runs before the engine, so that the
  // engine finds them as it would find the browser's own, in a browser that has neither.
  const PIP_SPY = `
    window.__pip = { calls: [], webkit: false };
    (function () {
      var proto = HTMLVideoElement.prototype;
      proto.webkitSupportsPresentationMode = function (mode) { return window.__pip.webkit && mode === 'picture-in-picture'; };
      proto.webkitSetPresentationMode = function (mode) { window.__pip.calls.push('webkit:' + mode); this.__mode = mode; };
      Object.defineProperty(proto, 'webkitPresentationMode', { configurable: true, get: function () { return this.__mode || 'inline'; } });
      proto.requestPictureInPicture = function () { window.__pip.calls.push('standard'); return Promise.resolve(); };
      Document.prototype.exitPictureInPicture = function () { window.__pip.calls.push('exit'); return Promise.resolve(); };
      // Leaving fullscreen, under both of the names WebKit gives it. In WebKit it also ends
      // picture in picture.
      proto.webkitExitFullscreen = function () { window.__pip.calls.push('exit fullscreen'); this.__mode = 'inline'; };
      proto.webkitExitFullScreen = function () { window.__pip.calls.push('exit fullScreen'); this.__mode = 'inline'; };
    })();
  `;

  test(`${name}: the picture in picture button sits with the player's own buttons and comes back`, { skip }, async () => {
    const { page, context, errors } = await open(WATCH, APP, PIP_SPY);
    try {
      const button = page.locator('#longform-pip');
      await button.waitFor({ state: 'attached', timeout: 5000 });
      const place = () => page.evaluate(() => {
        const b = document.getElementById('longform-pip');
        const box = b.getBoundingClientRect();
        return { parent: b.parentNode.className, first: b.parentNode.firstElementChild === b, floating: b.classList.contains('longform-floating'), width: box.width, height: box.height, label: b.getAttribute('aria-label') };
      });
      const first = await place();
      assert.equal(first.parent, 'player-controls-top');
      assert.equal(first.first, true);
      assert.equal(first.floating, false);
      assert.ok(first.width >= 40 && first.height >= 40, 'large enough to tap');
      assert.equal(first.label, 'Picture in picture');

      // The site hides its controls in one of two ways. Hidden, the button takes no touches.
      const hidden = await page.evaluate(() => {
        const b = document.getElementById('longform-pip');
        const controls = document.getElementById('player-control-container');
        const out = { shown: getComputedStyle(b).pointerEvents };
        controls.style.pointerEvents = 'none';
        out.deaf = getComputedStyle(b).pointerEvents;
        controls.style.pointerEvents = '';
        controls.style.visibility = 'hidden';
        out.invisible = getComputedStyle(b).visibility;
        controls.style.visibility = '';
        return out;
      });
      assert.deepEqual(hidden, { shown: 'auto', deaf: 'none', invisible: 'hidden' });

      // The site redraws its controls and the button is gone with them.
      await page.evaluate(() => {
        const row = document.querySelector('.player-controls-top');
        const fresh = row.cloneNode(false);
        row.replaceWith(fresh);
      });
      await page.waitForFunction(() => {
        const b = document.getElementById('longform-pip');
        return b && b.parentNode && b.parentNode.className === 'player-controls-top';
      }, null, { timeout: 5000 });

      // Tapping it asks for picture in picture and does not reach the player underneath.
      const tapped = await page.evaluate(() => {
        const reached = [];
        document.getElementById('player-container-id').addEventListener('click', () => reached.push('player'));
        document.getElementById('longform-pip').click();
        return { calls: window.__pip.calls.splice(0), reached };
      });
      assert.deepEqual(tapped.calls, ['standard'], 'a browser without Safari\'s own way is asked the standard way');
      assert.deepEqual(tapped.reached, []);

      // Safari's way, as on the iPhone.
      const safari = await page.evaluate(() => {
        const video = document.querySelector('#movie_player video');
        const button = document.getElementById('longform-pip');
        const steps = {};
        window.__pip.webkit = true;
        button.click();
        steps.entered = window.__pip.calls.splice(0);
        // The page does not get to close the small window, in any of the ways YouTube's
        // player has for it...
        video.webkitSetPresentationMode('inline');
        document.exitPictureInPicture();
        video.webkitExitFullscreen();
        video.webkitExitFullScreen();
        steps.pageTried = window.__pip.calls.splice(0);
        steps.modeAfterPage = video.webkitPresentationMode;
        // ...the button does, and so does the app.
        button.click();
        steps.left = window.__pip.calls.splice(0);
        window.dispatchEvent(new CustomEvent('longform-command', { detail: { cmd: 'togglePip' } }));
        steps.command = window.__pip.calls.splice(0);
        // Other modes are still the page's to ask for.
        video.__mode = 'inline';
        video.webkitSetPresentationMode('fullscreen');
        steps.fullscreen = window.__pip.calls.splice(0);
        // And so is leaving fullscreen.
        video.webkitExitFullscreen();
        video.__mode = 'fullscreen';
        video.webkitExitFullScreen();
        steps.leftFullscreen = window.__pip.calls.splice(0);
        steps.modeAtTheEnd = video.webkitPresentationMode;
        return steps;
      });
      assert.deepEqual(safari, {
        entered: ['webkit:picture-in-picture'],
        pageTried: [],
        modeAfterPage: 'picture-in-picture',
        left: ['webkit:inline'],
        command: ['webkit:picture-in-picture'],
        fullscreen: ['webkit:fullscreen'],
        leftFullscreen: ['exit fullscreen', 'exit fullScreen'],
        modeAtTheEnd: 'inline',
      });
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }

    // No row of controls to join: the button floats over the player instead.
    const bare = await open(WATCH + '&nocontrols=1', APP);
    try {
      await bare.page.locator('#longform-pip').waitFor({ state: 'attached', timeout: 5000 });
      const where = await bare.page.evaluate(() => {
        const b = document.getElementById('longform-pip');
        return { parent: b.parentNode.id, floating: b.classList.contains('longform-floating') };
      });
      assert.deepEqual(where, { parent: 'player-container-id', floating: true });
    } finally {
      await bare.context.close();
    }

    // Not a watch page: no button.
    const home = await open(HOME, APP);
    try {
      await home.page.waitForTimeout(1500);
      assert.equal(await home.page.locator('#longform-pip').count(), 0);
    } finally {
      await home.context.close();
    }
  });

  // A video element whose state the test controls, a clock the test moves, the lock screen's
  // buttons as the page registered them, and the app's words to the engine.
  const LEAVING = `
    window.__clock = 0;
    (function () {
      var real = Date.now;
      Date.now = function () { return real() + window.__clock; };
      if (!window.MediaSession) {
        // A browser without the lock screen's buttons gets stand-ins, for the engine to find.
        window.MediaSession = function MediaSession() {};
        window.MediaSession.prototype.setActionHandler = function () {};
        Object.defineProperty(Navigator.prototype, 'mediaSession', { configurable: true, value: new window.MediaSession() });
      }
      var register = MediaSession.prototype.setActionHandler;
      window.__remote = {};
      MediaSession.prototype.setActionHandler = function (action, handler) {
        window.__remote[action] = handler;
        return register.call(this, action, handler);
      };
    })();
    window.__video = { paused: false, plays: 0, pip: false };
    window.__say = function (cmd) { window.dispatchEvent(new CustomEvent('longform-command', { detail: { cmd: cmd } })); };
    window.__arm = function () {
      var video = document.querySelector('#movie_player video');
      Object.defineProperty(video, 'paused', { configurable: true, get: function () { return window.__video.paused; } });
      Object.defineProperty(video, 'ended', { configurable: true, get: function () { return false; } });
      Object.defineProperty(video, 'webkitPresentationMode', { configurable: true, get: function () {
        return window.__video.pip ? 'picture-in-picture' : 'inline';
      } });
      // Play and pause as scripts call them, the page's and the engine's. Each start is counted.
      video.play = function () {
        window.__video.plays++;
        window.__video.paused = false;
        video.dispatchEvent(new Event('play'));
        return Promise.resolve();
      };
      video.pause = function () { window.__pause(); };
      // A pause nobody in the page asked for: iOS's, as the app leaves the screen, or any other.
      // A video that is paused already says nothing.
      window.__pause = function () {
        if (window.__video.paused) return;
        window.__video.paused = true;
        video.dispatchEvent(new Event('pause'));
      };
      // A start nobody in the page asked for: iOS's own, as the app comes back to the screen.
      window.__start = function () {
        if (!window.__video.paused) return;
        window.__video.paused = false;
        video.dispatchEvent(new Event('play'));
      };
      // The page's own handlers for the lock screen's buttons, as YouTube's site registers them.
      navigator.mediaSession.setActionHandler('pause', function () { video.pause(); });
      navigator.mediaSession.setActionHandler('play', function () { video.play(); });
      navigator.mediaSession.setActionHandler('nexttrack', function () { window.__video.next = true; });
    };
    // The page gives a button of the lock screen back.
    window.__forget = function (action) {
      navigator.mediaSession.setActionHandler(action, null);
      delete window.__remote[action];
    };
    window.__resign = function () { window.__say('willResignActive'); };
    window.__background = function () { window.__say('didEnterBackground'); };
    window.__leave = function () { window.__resign(); window.__background(); };
    window.__return = function () { window.__say('willEnterForeground'); window.__say('didBecomeActive'); };
    window.__wait = function (ms) { window.__clock += ms; };
    // The app asks again 0.35, 0.9, 1.8 and 3.5 seconds after it left the screen.
    window.__repeats = function () {
      [350, 550, 900, 1700].forEach(function (ms) { window.__clock += ms; window.__say('resumeIfInterrupted'); });
      return window.__video.plays;
    };
  `;

  // What the person and the phone do, and how many times the video must have been started by
  // the end. `tap` is a real touch on the page.
  const LEAVINGS = [
    ['playing; the app is left; iOS pauses the video', 1, async (page) =>
      page.evaluate(() => { __leave(); __pause(); return __repeats(); })],
    ['playing; iOS pauses just before the app says it has left the screen', 1, async (page) =>
      page.evaluate(() => { __resign(); __pause(); __background(); return __repeats(); })],
    ['a touch on the page, then the phone is locked at once; iOS pauses', 1, async (page, tap) => {
      await tap();
      return page.evaluate(() => { __leave(); __pause(); return __repeats(); });
    }],
    ['paused by a touch; the app is left at once', 0, async (page, tap) => {
      await tap();
      return page.evaluate(() => { __pause(); __leave(); return __repeats(); });
    }],
    ['paused by a touch; the app is left six seconds later', 0, async (page, tap) => {
      await tap();
      return page.evaluate(() => { __pause(); __wait(6000); __leave(); return __repeats(); });
    }],
    ['paused in Control Centre; the phone is locked five seconds later', 0, async (page) =>
      page.evaluate(() => { __resign(); __remote.pause(); __wait(5000); __background(); return __repeats(); })],
    ['paused in Control Centre; the phone is locked a second later', 0, async (page) =>
      page.evaluate(() => { __resign(); __remote.pause(); __wait(1000); __background(); return __repeats(); })],
    ['paused in Control Centre and started again there; the phone is locked; iOS pauses', 2, async (page) =>
      page.evaluate(() => {
        __resign(); __remote.pause(); __wait(1500); __remote.play(); __wait(3000);
        __background(); __pause();
        return __repeats();
      })],
    ['not playing; started in Control Centre; the phone is locked; iOS pauses', 2, async (page) =>
      page.evaluate(() => {
        __video.paused = true;
        __resign(); __remote.play(); __wait(2000);
        __background(); __pause();
        return __repeats();
      })],
    ['paused by the phone (headphones pulled out) two seconds before the app is left', 0, async (page) =>
      page.evaluate(() => { __pause(); __wait(2000); __leave(); return __repeats(); })],
    ['paused by the phone while Control Centre is open; locked three seconds later', 0, async (page) =>
      page.evaluate(() => { __resign(); __pause(); __wait(3000); __background(); return __repeats(); })],
    ['paused on the lock screen while it plays on there', 1, async (page) =>
      page.evaluate(() => {
        __leave(); __pause();
        __wait(350); __say('resumeIfInterrupted');
        __wait(300); __remote.pause();
        [250, 900, 1700].forEach((ms) => { __wait(ms); __say('resumeIfInterrupted'); });
        return __video.plays;
      })],
    ['left and come back to; then paused by a touch and left again', 1, async (page, tap) => {
      await page.evaluate(() => { __leave(); __pause(); __repeats(); __return(); __wait(3000); });
      await tap();
      return page.evaluate(() => { __pause(); __leave(); return __repeats(); });
    }],
    ['paused by a touch, started again by a touch; the app is left; iOS pauses', 2, async (page, tap) => {
      await tap();
      await page.evaluate(() => { __pause(); __wait(3000); });
      await tap();
      return page.evaluate(() => {
        document.querySelector('#movie_player video').play();
        __wait(3000); __leave(); __pause();
        return __repeats();
      });
    }],
    ['paused by the phone earlier; another video on the page is paused as the app is left', 0, async (page) =>
      page.evaluate(() => {
        __pause(); __wait(5000);
        const other = document.createElement('video');
        document.body.appendChild(other);
        __leave();
        other.dispatchEvent(new Event('pause'));
        return __repeats();
      })],
    ['playing; the app is left; iOS pauses only after the app has stopped asking', 0, async (page) =>
      page.evaluate(() => { __leave(); __repeats(); __wait(5000); __pause(); __say('resumeIfInterrupted'); return __video.plays; })],
    ['iOS pauses 0.4 seconds before the app says it has left the screen', 1, async (page) =>
      page.evaluate(() => { __resign(); __wait(1000); __pause(); __wait(400); __background(); return __repeats(); })],
    ['paused by the phone 0.3 seconds before the phone is locked', 0, async (page) =>
      page.evaluate(() => { __pause(); __wait(300); __leave(); return __repeats(); })],
    ['played on; headphones are pulled out two seconds after the phone was locked', 1, async (page) =>
      page.evaluate(() => {
        __leave(); __pause();
        __wait(350); __say('resumeIfInterrupted');
        __wait(1650); __pause();
        [100, 1400].forEach((ms) => { __wait(ms); __say('resumeIfInterrupted'); });
        return __video.plays;
      })],
    ['started on the lock screen; the app is left half a second later; iOS pauses', 2, async (page) =>
      page.evaluate(() => {
        __video.paused = true;
        __resign(); __remote.play(); __wait(500);
        __background(); __pause();
        return __repeats();
      })],
    ['iOS pauses; pause is pressed on the lock screen before the video was started again', 0, async (page) =>
      page.evaluate(() => { __leave(); __pause(); __wait(100); __remote.pause(); return __repeats(); })],
    ['in picture in picture; the phone is locked; iOS pauses', 1, async (page) =>
      page.evaluate(() => { __video.pip = true; __leave(); __pause(); return __repeats(); })],
    ['in picture in picture; the app is left; paused in the small window a second later', 0, async (page) =>
      page.evaluate(() => {
        __video.pip = true;
        __leave(); __wait(350); __say('resumeIfInterrupted');
        __wait(650); __pause();
        [900, 1700].forEach((ms) => { __wait(ms); __say('resumeIfInterrupted'); });
        return __video.plays;
      })],
    ['paused on the lock screen; later it plays in the app again, and the page never heard it start; locked; iOS pauses', 2, async (page) =>
      page.evaluate(() => {
        __leave(); __pause(); __repeats();
        __wait(5000); __remote.pause();
        __wait(5000); __return();
        __wait(5000); __video.paused = false;
        __wait(5000); __leave(); __pause();
        return __repeats();
      })],
  ];

  // What the person and the phone do, and whether the video must be paused at the end.
  // `off`: the app is left, iOS pauses the video and it is started again; five seconds pass.
  // `tap` is a real touch on the page.
  const off = () => { __leave(); __pause(); __repeats(); __wait(5000); };
  const RETURNS = [
    ['played on off the screen; paused on the lock screen; iOS starts it as the app comes back', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __return(); __start(); return __video.paused; });
    }],
    ['the same, and the page hears of the start before the app says it is back', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __start(); __return(); return __video.paused; });
    }],
    ['the same, and the video plays already when the app says it is back, before the page hears of the start', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __video.paused = false; __return(); return __video.paused; });
    }],
    ['the same; the page hears of that start only when the video is paused again, and the pause is counted once', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000); __video.paused = false; __return();
        document.querySelector('#movie_player video').dispatchEvent(new Event('play'));
        return __video.paused && __longform.counters['Pauses kept'] === 1;
      });
    }],
    ['the same, and the page hears of the start between the app saying it returns and it being in front', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000);
        __say('willEnterForeground'); __wait(800); __start();
        return __video.paused;
      });
    }],
    ['the same, and the video plays when the app says it is in front, before the page hears of the start', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000);
        __say('willEnterForeground'); __wait(400); __video.paused = false; __wait(200); __say('didBecomeActive');
        return __video.paused;
      });
    }],
    ['the same; a second after the app is in front it is started, as by the play button of iOS\'s own player', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __return(); __start(); __wait(1000); __start(); return __video.paused; });
    }],
    ['the same; the app says it returns and four seconds later, still not in front, the video is started', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000);
        __say('willEnterForeground'); __wait(4000); __start();
        return __video.paused;
      });
    }],
    ['paused on the lock screen and started again there; the app is opened right after', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(2000); __remote.play(); __wait(300); __return(); return __video.paused; });
    }],
    ['paused on the lock screen; next is pressed there; the page starts the next video and the app is opened right after', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(2000); __remote.nexttrack(); __wait(1500); __start();
        __wait(300); __return();
        return __video.paused;
      });
    }],
    ['in the small window off the screen; paused with the headphones; started with the small window\'s button; the app is opened ten seconds later', false, async (page) =>
      page.evaluate(() => {
        __video.pip = true;
        __leave(); __repeats(); __wait(5000);
        __remote.pause(); __wait(3000); __start();
        __wait(10000); __return();
        return __video.paused;
      })],
    ['iOS pauses after the app stopped asking, so nothing played on; iOS starts it as the app comes back', false, async (page) =>
      page.evaluate(() => { __leave(); __repeats(); __wait(5000); __pause(); __wait(5000); __return(); __start(); return __video.paused; })],
    ['paused on the lock screen while iOS still held it paused; iOS starts it as the app comes back', true, async (page) =>
      page.evaluate(() => { __leave(); __pause(); __wait(100); __remote.pause(); __repeats(); __return(); __start(); return __video.paused; })],
    ['paused on the lock screen; back in the app; left again and come back to', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000); __return(); __start(); __wait(5000);
        __leave(); __repeats(); __wait(5000); __return();
        return __video.paused;
      });
    }],
    ['paused on the lock screen; iOS\'s start is heard of and undone; left again; the video plays when the app says it is back', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000); __start(); __return(); __wait(5000);
        __leave(); __repeats(); __wait(5000); __video.paused = false; __return();
        return __video.paused;
      });
    }],
    ['a kept pause ends with a start in the app: paused again by the phone, left and come back to, the video is started as it comes back', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000); __return(); __start(); __wait(1000); __start();
        __wait(3000); __pause(); __wait(1000);
        __leave(); __repeats(); __wait(5000); __return(); __start();
        return __video.paused;
      });
    }],
    ['paused on the lock screen; back in the app, and the phone is locked again at once', true, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __return(); __start(); __leave(); __repeats(); return __video.paused; });
    }],
    ['paused on the lock screen; back in the app; a second later Control Centre is opened and the small window\'s play button is pressed', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __return(); __start(); __wait(1000); __resign(); __wait(500); __start(); return __video.paused; });
    }],
    ['not a return: Control Centre is closed over a video that plays, and the page never heard it start', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(5000); __return(); __wait(5000);
        __resign(); __wait(1000); __video.paused = false; __wait(1000); __say('didBecomeActive');
        return __video.paused;
      });
    }],
    ['in the small window off the screen: paused with the headphones, started with the small window\'s button, paused with the headphones again; iOS starts it as the app comes back', true, async (page) =>
      page.evaluate(() => {
        __video.pip = true;
        __leave(); __repeats(); __wait(5000);
        __remote.pause(); __wait(3000); __start();
        __wait(10000); __remote.pause();
        __wait(10000); __video.paused = false; __return();
        return __video.paused;
      })],
    ['paused by a touch on the screen; the app is left and come back to; the video is started as it comes back', false, async (page, tap) => {
      await tap();
      return page.evaluate(() => { __pause(); __wait(3000); __leave(); __repeats(); __wait(5000); __return(); __start(); return __video.paused; });
    }],
    ['a page that leaves the lock screen\'s play button to iOS: paused there, started there, and the app is opened right after', false, async (page) => {
      await page.evaluate(() => __forget('play'));
      await page.evaluate(off);
      return page.evaluate(() => { __remote.pause(); __wait(5000); __start(); __wait(300); __return(); return __video.paused; });
    }],
    ['paused on the lock screen; the page gives the play button back to iOS; started there, and the app is opened right after', false, async (page) => {
      await page.evaluate(off);
      return page.evaluate(() => {
        __remote.pause(); __wait(2000); __forget('play'); __wait(3000); __start();
        __wait(300); __return();
        return __video.paused;
      });
    }],
  ];

  test(`${name}: only the pause that iOS makes as the app leaves the screen is undone`, { skip }, async () => {
    const results = [];
    for (const [what, wanted, steps] of LEAVINGS) {
      const { page, context, errors } = await open(WATCH, APP, LEAVING);
      try {
        await page.evaluate(() => window.__arm());
        const plays = await steps(page, () => page.locator('#pivot-home').tap());
        results.push([what, plays, errors]);
      } finally {
        await context.close();
      }
    }
    assert.deepEqual(results, LEAVINGS.map(([what, wanted]) => [what, wanted, []]));
  });

  test(`${name}: a pause made on the lock screen is still there when the app comes back`, { skip }, async () => {
    const results = [];
    for (const [what, wanted, steps] of RETURNS) {
      const { page, context, errors } = await open(WATCH, APP, LEAVING);
      try {
        await page.evaluate(() => window.__arm());
        const paused = await steps(page, () => page.locator('#pivot-home').tap());
        results.push([what, paused, errors]);
      } finally {
        await context.close();
      }
    }
    assert.deepEqual(results, RETURNS.map(([what, wanted]) => [what, wanted, []]));
  });

  test(`${name}: the app hears about the video, and a video that is still playing is left alone`, { skip }, async () => {
    const { page, context, errors } = await open(WATCH, APP, LEAVING);
    try {
      const plays = await page.evaluate(() => {
        window.__arm();
        window.__leave();
        window.__repeats();
        window.__return();
        return window.__video.plays;
      });
      assert.equal(plays, 0, 'nothing is started that was not paused');

      const posted = await page.evaluate(() => window.__posted);
      assert.deepEqual(posted[0], { type: 'ready', version: '0.1.2', page: '/watch' });
      const media = posted.filter((message) => message.type === 'media');
      assert.ok(media.length >= 1, 'the app hears about the video');
      assert.deepEqual(Object.keys(media[0]).sort(), ['hasVideo', 'pip', 'playing', 'type']);
      assert.deepEqual(media[0], { type: 'media', hasVideo: true, playing: true, pip: false });
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test(`${name}: another page starts its count of empty batches again`, { skip }, async () => {
    const { page, context, errors } = await open(HOME, APP);
    try {
      const left = await page.evaluate(() => {
        // A batch of "load more" results that holds only a Short, as the page would parse it.
        const batch = JSON.stringify({
          responseContext: { filler: new Array(601).join('x') },
          onResponseReceivedActions: [{ appendContinuationItemsAction: { targetId: 'feed-1', continuationItems: [
            { richItemRenderer: { content: { shortsLockupViewModel: { entityId: 's', onTap: { innertubeCommand: { reelWatchEndpoint: { videoId: 's' } } } } } } },
            { continuationItemRenderer: {} },
          ] } }],
        });
        const left = () => JSON.parse(batch).onResponseReceivedActions[0].appendContinuationItemsAction.continuationItems.length;
        const out = [left(), left(), left()];
        window.dispatchEvent(new CustomEvent('state-navigateend'));
        out.push(left(), left(), left(), left(), left());
        return out;
      });
      // Three batches on one page, then another page: its marker goes with its own fourth
      // batch, and the list after that one starts again.
      assert.deepEqual(left, [1, 1, 1, 1, 1, 1, 0, 1]);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test(`${name}: with its switch on, a playing video moves into picture in picture when the app is left`, { skip }, async () => {
    const PLAYING = PIP_SPY + `
      window.__pip.webkit = true;
      window.__playing = true;
      window.__say = function (cmd) { window.dispatchEvent(new CustomEvent('longform-command', { detail: { cmd: cmd } })); };
      window.__arm = function () {
        var video = document.querySelector('#movie_player video');
        Object.defineProperty(video, 'paused', { configurable: true, get: function () { return !window.__playing; } });
        Object.defineProperty(video, 'ended', { configurable: true, get: function () { return false; } });
      };
    `;
    const { page, context, errors } = await open(WATCH, { ...APP, autoPip: true }, PLAYING);
    try {
      const steps = await page.evaluate(() => {
        window.__arm();
        const out = {};
        window.__say('willResignActive');
        out.leaving = window.__pip.calls.splice(0);
        window.__say('didEnterBackground');
        window.__say('resumeIfInterrupted');
        window.__say('willEnterForeground');
        window.__say('didBecomeActive');
        out.returning = window.__pip.calls.splice(0);
        // Paused: the user is not watching, so nothing follows them out of the app.
        window.__playing = false;
        window.__say('willResignActive');
        window.__say('didBecomeActive');
        out.paused = window.__pip.calls.splice(0);
        return out;
      });
      assert.deepEqual(steps, { leaving: ['webkit:picture-in-picture'], returning: ['webkit:inline'], paused: [] });
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }

    // With the switch off, leaving the app starts no picture in picture.
    const off = await open(WATCH, APP, PLAYING);
    try {
      const calls = await off.page.evaluate(() => {
        window.__arm();
        window.__say('willResignActive');
        window.__say('didBecomeActive');
        return window.__pip.calls;
      });
      assert.deepEqual(calls, []);
    } finally {
      await off.context.close();
    }
  });

  test(`${name}: an ad that starts anyway is skipped, and the engine says so`, { skip }, async () => {
    const { page, context, errors } = await open(WATCH, { ...APP, debug: true });
    try {
      await page.evaluate(() => {
        const player = document.getElementById('movie_player');
        const video = player.querySelector('video');
        window.__ad = { soughtTo: null, skips: 0 };
        Object.defineProperty(video, 'duration', { configurable: true, get: () => 30 });
        Object.defineProperty(video, 'currentTime', {
          configurable: true,
          get: () => (window.__ad.soughtTo === null ? 2 : window.__ad.soughtTo),
          set: (value) => { window.__ad.soughtTo = value; },
        });
        const skip = document.createElement('button');
        skip.className = 'ytp-skip-ad-button';
        skip.addEventListener('click', () => { window.__ad.skips++; });
        player.appendChild(skip);
        player.classList.add('ad-showing');
      });
      await page.waitForFunction(() => window.__ad.skips > 0, null, { timeout: 5000 });
      const state = await page.evaluate(() => ({
        ad: window.__ad,
        counted: window.__longform.counters['Ad breaks skipped'],
        notes: document.getElementById('longform-notes') ? document.getElementById('longform-notes').textContent : null,
      }));
      assert.equal(state.ad.soughtTo, 30, 'the ad is wound to its end');
      assert.equal(state.counted, 1);
      assert.match(state.notes, /An ad started/);
      // The same ad is counted once, however long it stays.
      await page.waitForTimeout(1200);
      assert.equal(await page.evaluate(() => window.__longform.counters['Ad breaks skipped']), 1);
      assert.deepEqual(await page.evaluate(() => window.__violations), []);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test(`${name}: the app is told what was removed`, { skip }, async () => {
    const { page, context } = await open(HOME, APP);
    try {
      await page.waitForFunction(() => window.__posted.some((message) => message.type === 'stats'), null, { timeout: 6000 });
      const stats = await page.evaluate(() => window.__posted.filter((message) => message.type === 'stats').pop());
      assert.ok(stats.counters['Ads removed'] > 0);
      assert.ok(stats.counters['Shorts removed'] > 0);
      assert.ok(Array.isArray(stats.notes));
      for (const value of Object.values(stats.counters)) assert.equal(typeof value, 'number');
    } finally {
      await context.close();
    }
  });

  test(`${name}: with every switch off the page is left as it is`, { skip }, async () => {
    const off = { host: 'app', blockAds: false, hideShorts: false, backgroundPlay: false, pipButton: false, autoPip: false, debug: false, expose: true };
    const { page, context, errors } = await open(WATCH, off);
    try {
      const got = await seen(page);
      assert.deepEqual(got.player, site.playerResponse);
      assert.equal(got.watchText, site.watchText);
      assert.deepEqual(got.search, site.searchResponse);
      assert.deepEqual(got.pbj, site.channelPbj);
      assert.deepEqual(await page.evaluate(() => window.ytInitialData), site.initialData);
      for (const visible of ['#short-video', '#short-shelf', '#ad', '#pivot-shorts']) assert.equal(await shown(page, visible), true, visible);
      assert.equal(await shown(page, '#open-app'), false, '"Open App" leads nowhere inside the app');
      const heard = await page.evaluate(() => {
        document.dispatchEvent(new Event('visibilitychange'));
        return window.__seen.visibility;
      });
      assert.equal(heard, 2, 'both of the page\'s listeners hear the event');
      await page.waitForTimeout(1500);
      assert.equal(await page.locator('#longform-pip').count(), 0);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test(`${name}: outside YouTube the engine does nothing at all`, { skip }, async () => {
    const { page, context } = await open('https://accounts.google.com/signin', APP);
    try {
      const state = await page.evaluate(() => ({
        style: !!document.getElementById('longform-style'),
        posted: window.__posted.length,
        exposed: '__longform' in window,
        player: window.__seen.player,
      }));
      assert.equal(state.style, false);
      assert.equal(state.posted, 0);
      assert.equal(state.exposed, false);
      assert.deepEqual(state.player, site.playerResponse);
    } finally {
      await context.close();
    }
  });

  test(`${name}: closing`, { skip }, async () => {
    if (browser) await browser.close();
  });
}
