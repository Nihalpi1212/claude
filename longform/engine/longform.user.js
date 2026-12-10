// ==UserScript==
// @name         Longform for YouTube
// @namespace    longform.personal
// @version      0.1.2
// @description  YouTube's mobile site without ads or Shorts, with background play and picture in picture.
// @match        https://m.youtube.com/*
// @match        https://www.youtube.com/*
// @run-at       document-start
// @inject-into  page
// @grant        none
// @noframes
// @downloadURL  https://raw.githubusercontent.com/Nihalpi1212/claude/HEAD/longform/engine/longform.user.js
// @updateURL    https://raw.githubusercontent.com/Nihalpi1212/claude/HEAD/longform/engine/longform.user.js
// ==/UserScript==

// One file, two hosts. The Longform app injects it into every page at document start, with the
// user's settings in place of the empty object below. A userscript manager in Safari runs the same
// file unchanged, with the defaults.
//
// It has to run in the page's own JavaScript world, before the page's scripts: it replaces
// fetch, JSON.parse and a few other functions so that the data YouTube's code receives no longer
// holds ads or Shorts. What is not in the data is never drawn.
//
// YouTube's pages enforce Trusted Types. Nothing here may build HTML from text: no innerHTML, no
// document.write, no eval, no timers given a string. Elements are made with createElement.
(function () {
  'use strict';

  const VERSION = '0.1.2';
  const GIVEN = /*__LONGFORM_CONFIG__*/{};

  // The natives, taken before anything below replaces them.
  const parseJSON = JSON.parse;
  const toJSON = JSON.stringify;
  const own = Object.prototype.hasOwnProperty;

  // ---------------------------------------------------------------------------------------------
  // Core: plain functions on plain data. Node loads this part alone to test it.
  // ---------------------------------------------------------------------------------------------

  function settingsFrom(given) {
    const settings = {
      host: 'userscript',
      blockAds: true,
      hideShorts: true,
      backgroundPlay: true,
      pipButton: true,
      autoPip: false,
      debug: false,
      expose: false,
    };
    if (given && typeof given === 'object') {
      for (const key in settings) {
        if (own.call(given, key) && typeof given[key] === typeof settings[key]) settings[key] = given[key];
      }
    }
    return settings;
  }

  // ---- Shorts addresses

  const SITE = '(?:https?:\\/\\/(?:[a-z0-9-]+\\.)?youtube\\.com)?';
  const SHORT_URL = new RegExp('^' + SITE + '\\/shorts(?:\\/([A-Za-z0-9_-]{6,20}))?\\/?(?:[?#].*)?$');
  const SHORTS_TAB_URL = new RegExp(
    '^(' + SITE + '\\/(?:@[^\\/?#]+|channel\\/[^\\/?#]+|c\\/[^\\/?#]+|user\\/[^\\/?#]+|hashtag\\/[^\\/?#]+))\\/shorts\\/?(?:[?#].*)?$'
  );

  /**
   * Where to go instead of a Shorts address, or null when the address is not one.
   * A Short is an ordinary video: `/shorts/<id>` plays in the normal player at `/watch?v=<id>`.
   */
  function shortsTarget(url) {
    if (typeof url !== 'string' || url.indexOf('/shorts') < 0) return null;
    let match = SHORT_URL.exec(url);
    if (match) {
      if (!match[1]) return '/';
      const start = /[?&]t=([0-9hms]{1,12})(?:[&#]|$)/.exec(url);
      return '/watch?v=' + match[1] + (start ? '&t=' + start[1] : '');
    }
    match = SHORTS_TAB_URL.exec(url);
    if (match) return match[1].indexOf('/hashtag/') >= 0 ? match[1] : match[1] + '/videos';
    return null;
  }

  // ---- Recognising ads and Shorts in YouTube's data

  // Properties of a player response that schedule ads. Without them the player has no ad to play.
  const AD_KEYS = ['adPlacements', 'playerAds', 'adSlots'];

  // List items that are an ad or a promotion for a paid product.
  const AD_ITEMS = {
    adSlotRenderer: 1,
    promotedVideoRenderer: 1,
    compactPromotedVideoRenderer: 1,
    promotedSparklesWebRenderer: 1,
    promotedSparklesTextSearchRenderer: 1,
    searchPyvRenderer: 1,
    carouselAdRenderer: 1,
    inFeedAdLayoutRenderer: 1,
    statementBannerRenderer: 1,
    brandVideoSingletonRenderer: 1,
    brandVideoShelfRenderer: 1,
    primetimePromoRenderer: 1,
  };

  // Messages shown over the player: "get Premium", and the notice about ad blockers.
  const AD_MESSAGES = ['upsellDialogRenderer', 'enforcementMessageViewModel', 'bkaEnforcementMessageViewModel'];

  // List items that are Shorts whatever they link to.
  const SHORTS_ITEMS = { reelShelfRenderer: 1, reelItemRenderer: 1, shortsLockupViewModel: 1 };

  // Large parts of a response that hold neither ads nor Shorts. Not walked, to save time.
  const SKIP = {
    responseContext: 1,
    frameworkUpdates: 1,
    streamingData: 1,
    captions: 1,
    storyboards: 1,
    microformat: 1,
    playbackTracking: 1,
    videoDetails: 1,
    attestation: 1,
    heartbeatParams: 1,
  };

  const CONTINUATIONS = { continuationItemRenderer: 1, continuationItemViewModel: 1 };

  // The "Shorts" filter chip of a playlist carries this parameter in every language.
  const SHORTS_CHIP_PARAMS = 'wgYCGAE%3D';

  function webMetadata(command) {
    const metadata = command && command.commandMetadata;
    return (metadata && metadata.webCommandMetadata) || null;
  }

  /** True for a command that opens the Shorts player. */
  function isReelCommand(command) {
    if (!command || typeof command !== 'object') return false;
    if (command.reelWatchEndpoint) return true;
    const web = webMetadata(command);
    if (!web) return false;
    return web.webPageType === 'WEB_PAGE_TYPE_SHORTS' || (typeof web.url === 'string' && /^\/shorts(?:[/?#]|$)/.test(web.url));
  }

  /** The command a list item runs when it is tapped. The three places YouTube keeps it. */
  function tapCommand(item) {
    if (item.navigationEndpoint) return item.navigationEndpoint;
    if (item.onTap) return item.onTap.innertubeCommand || item.onTap;
    const context = item.rendererContext && item.rendererContext.commandContext;
    if (context && context.onTap) return context.onTap.innertubeCommand || context.onTap;
    return null;
  }

  function hasShortsBadge(item) {
    const overlays = item.thumbnailOverlays;
    if (!Array.isArray(overlays)) return false;
    for (let i = 0; i < overlays.length; i++) {
      const status = overlays[i] && overlays[i].thumbnailOverlayTimeStatusRenderer;
      if (status && status.style === 'SHORTS') return true;
    }
    return false;
  }

  function isShortsChip(chip) {
    if (chip.text === 'Shorts' || chip.accessibilityLabel === 'Shorts') return true;
    const tap = chip.tapCommand && (chip.tapCommand.innertubeCommand || chip.tapCommand);
    return !!(tap && tap.browseEndpoint && tap.browseEndpoint.params === SHORTS_CHIP_PARAMS);
  }

  /** The name of the renderer that makes this list item a Short or a way into Shorts, else null. */
  function shortsLeaf(element) {
    for (const key in element) {
      const item = element[key];
      if (!item || typeof item !== 'object' || Array.isArray(item)) continue;
      if (SHORTS_ITEMS[key] === 1) return key;
      if (key === 'tabRenderer') {
        // A channel's Shorts tab. Left alone while it is the open tab, which only happens when
        // the page was reached in a way the navigation rules below did not see.
        const web = webMetadata(item.endpoint);
        if (!item.selected && web && typeof web.url === 'string' && /\/shorts\/?$/.test(web.url)) return key;
        continue;
      }
      if (key === 'chipViewModel' || key === 'chipCloudChipRenderer') {
        if (isShortsChip(item)) return key;
        continue;
      }
      if (isReelCommand(tapCommand(item)) || item.shouldDisplayAsBigShortsSingleton === true || hasShortsBadge(item)) {
        return key;
      }
    }
    return null;
  }

  function adLeaf(element) {
    for (const key in element) {
      if (AD_ITEMS[key] === 1) return key;
    }
    return null;
  }

  function contentCount(items) {
    let count = 0;
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      if (!item || typeof item !== 'object') continue;
      let isContinuation = false;
      for (const key in item) {
        if (CONTINUATIONS[key] === 1) isContinuation = true;
      }
      if (!isContinuation) count++;
    }
    return count;
  }

  /**
   * Removes ads and Shorts from a response, in place.
   *
   * `options` is `{ ads, shorts }`. `memory` is kept between calls by the caller; it counts
   * batches that came back holding nothing but Shorts. Returns how many things were removed.
   */
  function pruneTree(root, options, memory) {
    const removed = { ads: 0, shorts: 0, names: {} };
    if (!root || typeof root !== 'object' || !options || (!options.ads && !options.shorts)) return removed;
    const state = memory || {};
    if (!state.emptyBatches) state.emptyBatches = {};
    // Lists that lost every item, with the reason: the section around such a list goes too.
    const emptied = new WeakMap();

    // The renderer that got the last item removed, for the tally.
    let leaf = null;

    function kindOf(element) {
      if (options.ads && (leaf = adLeaf(element))) return 'ads';
      if (options.shorts && (leaf = shortsLeaf(element))) return 'shorts';
      return null;
    }

    function classify(element) {
      // A grid cell or a full-width section holding exactly one thing goes with that thing.
      const holder = element.richItemRenderer || element.richSectionRenderer;
      const inner = holder && holder.content;
      if (inner && typeof inner === 'object' && !Array.isArray(inner)) {
        const kind = kindOf(inner);
        if (kind) return kind;
      }
      return kindOf(element);
    }

    function shelfItems(shelf) {
      const content = shelf.content;
      if (!content || typeof content !== 'object') return null;
      const list =
        content.verticalListRenderer ||
        content.horizontalListRenderer ||
        content.expandedShelfContentsRenderer ||
        content.gridRenderer;
      return list ? list.items : null;
    }

    /** After its children were pruned: is this item a container with nothing left in it? */
    function deadContainer(element) {
      let part;
      if ((part = element.itemSectionRenderer) && emptied.has(part.contents)) return emptied.get(part.contents);
      if ((part = element.gridShelfViewModel) && emptied.has(part.contents)) return emptied.get(part.contents);
      if ((part = element.richShelfRenderer) && emptied.has(part.contents)) return emptied.get(part.contents);
      if ((part = element.horizontalCardListRenderer) && emptied.has(part.cards)) return emptied.get(part.cards);
      if ((part = element.shelfRenderer)) {
        const items = shelfItems(part);
        if (items && emptied.has(items)) return emptied.get(items);
      }
      const holder = element.richItemRenderer || element.richSectionRenderer;
      const inner = holder && holder.content;
      if (inner && typeof inner === 'object' && !Array.isArray(inner)) return deadContainer(inner);
      return null;
    }

    // A batch of "load more" results that held only Shorts leaves just its "load more" marker.
    // The page shows the marker at once and so asks for the next batch at once. A few such rounds
    // are fine; a feed made only of Shorts would go on for ever, so then the marker goes too.
    function guardContinuation(action, items) {
      const key = String(action.targetId || 'feed');
      if (contentCount(items) > 0) {
        state.emptyBatches[key] = 0;
        return;
      }
      state.emptyBatches[key] = (state.emptyBatches[key] || 0) + 1;
      if (state.emptyBatches[key] > 3) {
        // Without its marker this list asks for nothing more. The next list of that name is
        // another search or another page, and starts with a count of its own.
        items.length = 0;
        state.emptyBatches[key] = 0;
      }
    }

    function walkObject(object, depth) {
      if (depth > 120) return;
      if (options.ads) {
        for (let i = 0; i < AD_KEYS.length; i++) {
          if (own.call(object, AD_KEYS[i])) {
            delete object[AD_KEYS[i]];
            removed.ads++;
          }
        }
        const messages = object.auxiliaryUi && object.auxiliaryUi.messageRenderers;
        if (messages && typeof messages === 'object') {
          for (let i = 0; i < AD_MESSAGES.length; i++) {
            if (own.call(messages, AD_MESSAGES[i])) {
              delete messages[AD_MESSAGES[i]];
              removed.ads++;
            }
          }
        }
      }
      for (const key in object) {
        const value = object[key];
        if (!value || typeof value !== 'object' || SKIP[key] === 1) continue;
        if (key === 'playerResponse' && !options.ads) continue;
        if (Array.isArray(value)) {
          const hadContent = key === 'continuationItems' && contentCount(value) > 0;
          walkArray(value, depth + 1);
          if (hadContent && options.shorts) guardContinuation(object, value);
        } else {
          walkObject(value, depth + 1);
        }
      }
    }

    function walkArray(array, depth) {
      if (depth > 120) return;
      const before = array.length;
      let kept = 0;
      let lastKind = null;
      let i = 0;
      try {
        for (; i < before; i++) {
          const element = array[i];
          if (element && typeof element === 'object') {
            if (Array.isArray(element)) {
              walkArray(element, depth + 1);
            } else {
              let kind = classify(element);
              if (!kind) {
                walkObject(element, depth + 1);
                kind = deadContainer(element);
                if (kind) leaf = 'emptied section';
              }
              if (kind) {
                removed[kind]++;
                removed.names[leaf] = (removed.names[leaf] || 0) + 1;
                lastKind = kind;
                continue;
              }
            }
          }
          array[kept++] = element;
        }
      } finally {
        // After a failure the items not yet looked at stay, in order, so that the list is whole.
        while (i < before) array[kept++] = array[i++];
        if (kept !== before) {
          array.length = kept;
          if (kept === 0) emptied.set(array, lastKind);
        }
      }
    }

    try {
      if (Array.isArray(root)) walkArray(root, 0);
      else walkObject(root, 0);
    } catch (error) {
      removed.error = String((error && error.message) || error);
    }
    return removed;
  }

  /** A quick test on a response's text: can it hold anything `pruneTree` would remove? */
  function makeNeedle(options) {
    const words = [];
    if (options && options.ads) {
      words.push.apply(words, AD_KEYS);
      words.push.apply(words, Object.keys(AD_ITEMS));
      words.push.apply(words, AD_MESSAGES);
    }
    if (options && options.shorts) {
      words.push.apply(words, Object.keys(SHORTS_ITEMS));
      words.push('reelWatchEndpoint', 'WEB_PAGE_TYPE_SHORTS', 'SHORTS', 'Shorts', 'shouldDisplayAsBigShortsSingleton');
    }
    return words.length ? new RegExp('"(?:' + words.join('|') + ')"') : null;
  }

  /**
   * Prunes a response that is still text. Returns null when nothing was removed, so the caller
   * can hand the original on untouched; else `{ text, ads, shorts, error }`.
   *
   * The text is written back in the shape it came in. The watch page's response is a list of
   * parts separated by a line break, which the page reads as it streams in.
   */
  function pruneText(text, options, needle, memory) {
    if (typeof text !== 'string' || text.length < 200) return null;
    if (needle && !needle.test(text)) return null;
    let prefix = '';
    let body = text;
    if (body.charCodeAt(0) === 41 && body.indexOf(")]}'") === 0) {
      const lineEnd = body.indexOf('\n');
      if (lineEnd < 0) return null;
      prefix = body.slice(0, lineEnd + 1);
      body = body.slice(lineEnd + 1);
    }
    let data;
    try {
      data = parseJSON(body);
    } catch (error) {
      return null;
    }
    if (!data || typeof data !== 'object') return null;
    const removed = pruneTree(data, options, memory);
    // A walk that stopped half way is reported even when it had removed nothing by then.
    if (!removed.ads && !removed.shorts) return removed.error ? { text, ads: 0, shorts: 0, error: removed.error } : null;
    let out;
    if (Array.isArray(data)) {
      // A line break between tokens can only be a separator: inside a string it is escaped.
      const separator = body.indexOf('},\r\n{') >= 0 ? ',\r\n' : body.indexOf('},\n{') >= 0 ? ',\n' : ',';
      out = '[' + data.map((part) => toJSON(part)).join(separator) + ']';
    } else {
      out = toJSON(data);
    }
    return { text: prefix + out, ads: removed.ads, shorts: removed.shorts, error: removed.error };
  }

  /**
   * Finds the parts of a response that is a list of parts, while its text is still arriving.
   * The watch page's response is such a list: the player's part first and the rest a moment
   * later, and the page starts the video on the first without waiting for the second.
   * `feed` takes the next piece of text and returns, in order, each part that is now complete
   * (`part: true`) and the text between parts (`part: false`). Joined, they are the text fed.
   */
  function makeSplitter() {
    let depth = 0;
    let inString = false;
    let escaped = false;
    let collecting = false;
    let pending = '';
    return {
      feed(text) {
        const out = [];
        let plainFrom = 0;
        let partFrom = collecting ? 0 : -1;
        for (let i = 0; i < text.length; i++) {
          const c = text.charCodeAt(i);
          if (inString) {
            if (escaped) escaped = false;
            else if (c === 92) escaped = true;
            else if (c === 34) inString = false;
            continue;
          }
          if (c === 34) {
            inString = true;
          } else if (c === 123 || c === 91) {
            depth++;
            if (depth === 2 && !collecting) {
              if (i > plainFrom) out.push({ text: text.slice(plainFrom, i), part: false });
              collecting = true;
              partFrom = i;
            }
          } else if (c === 125 || c === 93) {
            depth--;
            if (depth === 1 && collecting) {
              out.push({ text: pending + text.slice(partFrom, i + 1), part: true });
              pending = '';
              collecting = false;
              plainFrom = i + 1;
            }
          }
        }
        if (collecting) pending += text.slice(partFrom);
        else if (plainFrom < text.length) out.push({ text: text.slice(plainFrom), part: false });
        return out;
      },
      /** The beginning of a part that has not ended yet. */
      held() {
        return pending;
      },
    };
  }

  // ---- Style sheet

  const AD_SELECTORS = [
    'ad-slot-renderer',
    'ytm-rich-item-renderer:has(> ad-slot-renderer)',
    'ytm-item-section-renderer:has(> lazy-list > ad-slot-renderer:only-child)',
    'ytm-promoted-video-renderer',
    'ytm-promoted-sparkles-web-renderer',
    'ytm-promoted-sparkles-text-search-renderer',
    'ytm-companion-slot',
    'ytm-companion-ad-renderer',
    '.companion-ad-container',
    'ytm-statement-banner-renderer',
    'ytm-brand-video-singleton-renderer',
    'ytm-brand-video-shelf-renderer',
    'ad-disclosure-banner-view-model',
    'ytm-mealbar.mealbar-promo-renderer',
    '.ytp-ad-action-interstitial',
  ];

  const SHORTS_SELECTORS = [
    'ytm-pivot-bar-item-renderer:has(> .pivot-shorts)',
    'ytm-reel-shelf-renderer',
    'ytm-item-section-renderer:has(> lazy-list > ytm-reel-shelf-renderer:only-child)',
    'ytm-shorts-lockup-view-model',
    'ytm-shorts-lockup-view-model-v2',
    'grid-shelf-view-model:has(ytm-shorts-lockup-view-model, ytm-shorts-lockup-view-model-v2)',
    'ytm-rich-section-renderer:has(ytm-reel-shelf-renderer, ytm-shorts-lockup-view-model, ytm-shorts-lockup-view-model-v2)',
    'ytm-rich-item-renderer:has(> ytm-shorts-lockup-view-model, > ytm-shorts-lockup-view-model-v2)',
    'ytm-video-with-context-renderer:has(.big-shorts-singleton, [data-style="SHORTS"], a[href^="/shorts/"])',
    'ytm-compact-video-renderer:has([data-style="SHORTS"], a[href^="/shorts/"])',
    'yt-lockup-view-model:has(a[href^="/shorts/"])',
    'yt-tab-shape[tab-title="Shorts"]',
    'chip-view-model:has(button[aria-label="Shorts"])',
  ];

  // "Open App" buttons. In the app they lead nowhere; in Safari they leave the page.
  const APP_LINK_SELECTORS = ['a[href^="vnd.youtube:"]', 'ytm-button-renderer:has(> a[href^="vnd.youtube:"])'];

  // Among the player's own buttons, the button takes touches when they do: the site hides its
  // controls by making them invisible, or see-through and deaf to touches, and the button must
  // not be the one thing there that still answers.
  const BUTTON_CSS = [
    '#longform-pip{-webkit-appearance:none;appearance:none;background:none;border:0;margin:0;padding:0;',
    'min-width:40px;min-height:40px;display:inline-flex;align-items:center;justify-content:center;',
    'color:#fff;cursor:pointer;-webkit-tap-highlight-color:transparent}',
    '#longform-pip svg{width:24px;height:24px;display:block;fill:currentColor;pointer-events:none;',
    'filter:drop-shadow(0 0 2px rgba(0,0,0,.5))}',
    '#longform-pip.longform-floating{position:absolute;top:4px;left:4px;z-index:70;opacity:0;',
    'pointer-events:none;transition:opacity .15s}',
    '#longform-pip.longform-floating.longform-show{opacity:1;pointer-events:auto}',
    '#longform-notes{position:fixed;left:6px;right:6px;bottom:64px;z-index:2147483646;max-height:30vh;overflow:hidden;',
    'padding:6px 8px;border-radius:8px;background:rgba(0,0,0,.78);color:#9fe8ee;font:11px/1.35 ui-monospace,Menlo,monospace;',
    'white-space:pre-wrap;pointer-events:none}',
  ].join('');

  /** The style sheet for these settings. One rule per selector: a selector a browser does not
   *  know then costs only itself. */
  function styleSheet(settings) {
    const hide = (selector) => selector + '{display:none !important}';
    const rules = [];
    if (settings.blockAds) rules.push.apply(rules, AD_SELECTORS.map(hide));
    if (settings.hideShorts) rules.push.apply(rules, SHORTS_SELECTORS.map(hide));
    rules.push.apply(rules, APP_LINK_SELECTORS.map(hide));
    // The microphone is not available to the page inside the app.
    if (settings.host === 'app') rules.push(hide('.ytSearchboxComponentVoiceSearchWrapper'));
    rules.push(BUTTON_CSS);
    return rules.join('\n');
  }

  const core = {
    VERSION,
    settingsFrom,
    shortsTarget,
    isReelCommand,
    pruneTree,
    pruneText,
    makeNeedle,
    makeSplitter,
    styleSheet,
  };

  if (typeof window === 'undefined' || typeof document === 'undefined') {
    if (typeof module === 'object' && module && typeof module.exports === 'object') module.exports = core;
    return;
  }

  // ---------------------------------------------------------------------------------------------
  // In the page
  // ---------------------------------------------------------------------------------------------

  // The app injects this file into every page of its web view, sign-in included. It only acts
  // on YouTube's own site, in the top frame.
  if (window.top !== window.self) return;
  if (!/(?:^|\.)youtube\.com$/.test(location.hostname) || /^(?:music|studio|tv|kids)\./.test(location.hostname)) return;
  const RAN = Symbol.for('longform.engine');
  if (window[RAN]) return;
  window[RAN] = true;

  const settings = settingsFrom(GIVEN);
  const prune = { ads: settings.blockAds, shorts: settings.hideShorts };
  const pruning = prune.ads || prune.shorts;
  const needle = makeNeedle(prune);
  const memory = {};
  const now = () => Date.now();

  // ---- Reporting to the app

  let bridge = null;
  try {
    bridge = (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.longform) || null;
  } catch (error) {
    bridge = null;
  }
  function post(message) {
    if (!bridge) return;
    try {
      bridge.postMessage(message);
    } catch (error) {
      // The app is gone or the page is going away. Nothing to do.
    }
  }

  const counters = {};
  const notes = [];
  let statsTimer = 0;
  function sendStatsSoon() {
    if (statsTimer || !bridge) return;
    statsTimer = setTimeout(() => {
      statsTimer = 0;
      post({ type: 'stats', counters, notes });
    }, 1500);
  }
  function count(name, amount) {
    counters[name] = (counters[name] || 0) + (amount === undefined ? 1 : amount);
    sendStatsSoon();
  }
  function note(text) {
    const line = String(text).slice(0, 160);
    if (notes[notes.length - 1] === line) return;
    notes.push(line);
    if (notes.length > 8) notes.shift();
    sendStatsSoon();
    showNotes();
  }
  function tally(removed) {
    if (removed.ads) count('Ads removed', removed.ads);
    if (removed.shorts) count('Shorts removed', removed.shorts);
    if (removed.error) note('Pruning stopped early: ' + removed.error);
  }
  /** Runs one part of the engine. A part that fails must not take the others, or the page, down. */
  function part(name, body) {
    try {
      body();
    } catch (error) {
      count('Errors');
      note(name + ' failed: ' + ((error && error.message) || error));
    }
  }
  /** The same for a function that is called later, by a timer or an event. */
  function safely(name, body) {
    return function () {
      try {
        return body.apply(this, arguments);
      } catch (error) {
        count('Errors');
        note(name + ' failed: ' + ((error && error.message) || error));
        return undefined;
      }
    };
  }
  function pruneData(data) {
    const removed = pruneTree(data, prune, memory);
    tally(removed);
    return removed.ads + removed.shorts;
  }
  function pruneString(text) {
    const out = pruneText(text, prune, needle, memory);
    if (!out) return text;
    tally(out);
    return out.text;
  }

  let noteBox = null;
  function showNotes() {
    if (!settings.debug || !document.documentElement) return;
    if (!noteBox || !noteBox.isConnected) {
      noteBox = document.createElement('div');
      noteBox.id = 'longform-notes';
      document.documentElement.appendChild(noteBox);
    }
    noteBox.textContent = notes.join('\n');
  }

  // ---- Leaving a Shorts address the page was opened on

  if (settings.hideShorts) {
    const first = shortsTarget(location.pathname + location.search);
    if (first) {
      try {
        window.stop();
      } catch (error) {
        // Not stopping only means the Shorts page loads a little further before it is replaced.
      }
      location.replace(first);
      return;
    }
  }

  // ---- The data the page receives

  // Every InnerTube call that can carry a list of videos or a player response.
  const API = /\/youtubei\/v1\/(player|get_watch|next|browse|search|guide|reel\/reel_item_watch|reel\/reel_watch_sequence|navigation\/resolve_url)(?:[/?]|$)/;
  // A page asked for by address alone comes back through XMLHttpRequest as "<address>?pbj=1".
  const PBJ = /[?&]pbj=1(?:&|$)/;

  if (pruning) {
    part('feed memory', () => {
      // The count of empty "load more" batches is about one page's lists. Another page starts
      // without one.
      window.addEventListener('state-navigateend', () => {
        memory.emptyBatches = {};
      }, true);
    });

    part('JSON.parse', () => {
      JSON.parse = new Proxy(parseJSON, {
        apply(target, self, args) {
          const value = Reflect.apply(target, self, args);
          try {
            const text = args[0];
            if (value && typeof value === 'object' && typeof text === 'string' && text.length > 400 && needle.test(text)) {
              pruneData(value);
            }
          } catch (error) {
            // The page gets what it would have got without this script.
          }
          return value;
        },
      });
    });

    part('Response.json', () => {
      Response.prototype.json = new Proxy(Response.prototype.json, {
        apply(target, self, args) {
          return Reflect.apply(target, self, args).then((value) => {
            try {
              if (value && typeof value === 'object' && (Array.isArray(value) || value.responseContext || value.playerResponse)) {
                pruneData(value);
              }
            } catch (error) {
              // As above.
            }
            return value;
          });
        },
      });
    });

    part('fetch', () => {
      const nativeFetch = window.fetch;
      if (typeof nativeFetch !== 'function') return;

      // The watch page reads its response as a stream, so removing things from the parsed
      // result would come too late. The response is read here in full, pruned, and handed on
      // as a new response that looks like the one that arrived.
      /** A response with another body, that otherwise looks like the one that arrived. */
      function withBody(response, body) {
        const headers = new Headers(response.headers);
        headers.delete('content-length');
        headers.delete('content-encoding');
        const replaced = new Response(body, {
          status: response.status,
          statusText: response.statusText,
          headers,
        });
        for (const name of ['url', 'type', 'redirected']) {
          try {
            Object.defineProperty(replaced, name, { value: response[name], configurable: true });
          } catch (error) {
            // A difference in these does not stop the page reading the body.
          }
        }
        return replaced;
      }

      function replace(response) {
        if (!response || response.status !== 200) return response;
        let copy;
        try {
          copy = response.clone();
        } catch (error) {
          return response;
        }
        return copy
          .text()
          .then((text) => {
            const out = pruneText(text, prune, needle, memory);
            if (!out) return response;
            tally(out);
            return withBody(response, out.text);
          })
          .catch(() => response);
      }

      const canStream = typeof ReadableStream === 'function' && typeof TextDecoder === 'function' &&
        typeof TextEncoder === 'function';

      /**
       * The same for the watch page's response, without making the page wait for all of it:
       * each part is pruned and handed on as soon as it has arrived. Waiting for the whole
       * response would delay the start of every video by the time its second part takes.
       */
      function replaceAsItArrives(response) {
        if (!canStream || !response || response.status !== 200 || !response.body || response.bodyUsed) return replace(response);
        let reader = null;
        const decoder = new TextDecoder();
        const encoder = new TextEncoder();
        const splitter = makeSplitter();
        // '' until the first character has been seen. Then 'parts' for a list of parts, 'whole'
        // for anything else (pruned once it is complete), 'through' after a failure in here.
        let mode = '';
        let kept = '';

        function pruned(text) {
          try {
            const out = pruneText(text, prune, needle, memory);
            if (!out) return text;
            tally(out);
            return out.text;
          } catch (error) {
            return text;
          }
        }
        function send(controller, text) {
          if (!text) return false;
          controller.enqueue(encoder.encode(text));
          return true;
        }
        /** Takes the next piece of the response. True when something was handed on. */
        function take(controller, text) {
          if (!text) return false;
          if (mode === 'through') return send(controller, text);
          if (!mode) {
            kept += text;
            const first = /\S/.exec(kept);
            if (!first) return false;
            mode = first[0] === '[' ? 'parts' : 'whole';
            if (mode === 'whole') return false;
            text = kept;
            kept = '';
          } else if (mode === 'whole') {
            kept += text;
            return false;
          }
          const held = splitter.held();
          let pieces;
          try {
            pieces = splitter.feed(text);
          } catch (error) {
            // Everything handed on so far is the response up to `held`. Go on unchanged.
            mode = 'through';
            return send(controller, held + text);
          }
          let sent = false;
          for (const piece of pieces) {
            if (send(controller, piece.part ? pruned(piece.text) : piece.text)) sent = true;
          }
          return sent;
        }
        function finish(controller) {
          take(controller, decoder.decode());
          if (mode === 'parts') send(controller, splitter.held());
          else if (mode === 'whole') send(controller, pruned(kept));
          else if (!mode) send(controller, kept);
          controller.close();
        }

        const body = new ReadableStream({
          pull(controller) {
            // A pull that hands nothing on is not followed by another one, so this reads on
            // until it has handed something on or the response has ended.
            const next = () => reader.read().then((step) => {
              if (step.done) {
                finish(controller);
                return undefined;
              }
              return take(controller, decoder.decode(step.value, { stream: true })) ? undefined : next();
            });
            return next();
          },
          cancel(reason) {
            return reader.cancel(reason);
          },
        });
        // The new response first, the original's reader second: if either cannot be had, the
        // original is still whole and goes the slower way. Nothing reads before this returns.
        try {
          const replaced = withBody(response, body);
          reader = response.body.getReader();
          return replaced;
        } catch (error) {
          return replace(response);
        }
      }

      // The call whose response arrives in parts.
      const IN_PARTS = /\/youtubei\/v1\/get_watch(?:[/?]|$)/;

      window.fetch = new Proxy(nativeFetch, {
        apply(target, self, args) {
          const promise = Reflect.apply(target, self, args);
          let url = '';
          try {
            const input = args[0];
            url = typeof input === 'string' ? input : input && typeof input.url === 'string' ? input.url : String(input);
          } catch (error) {
            url = '';
          }
          if (!API.test(url)) return promise;
          return promise.then(IN_PARTS.test(url) ? replaceAsItArrives : replace);
        },
      });
    });

    part('XMLHttpRequest', () => {
      const proto = window.XMLHttpRequest && XMLHttpRequest.prototype;
      if (!proto) return;
      const watched = new WeakMap();
      proto.open = new Proxy(proto.open, {
        apply(target, self, args) {
          try {
            const url = String(args[1]);
            if (PBJ.test(url) || API.test(url)) watched.set(self, { raw: null, text: null, walked: false });
            else watched.delete(self);
          } catch (error) {
            // Not watched then.
          }
          return Reflect.apply(target, self, args);
        },
      });

      function pruned(state, raw) {
        if (state.raw !== raw) {
          state.raw = raw;
          state.text = pruneString(raw);
        }
        return state.text;
      }

      const textGetter = Object.getOwnPropertyDescriptor(proto, 'responseText');
      const responseGetter = Object.getOwnPropertyDescriptor(proto, 'response');
      if (!textGetter || !textGetter.get || !responseGetter || !responseGetter.get) return;

      Object.defineProperty(proto, 'responseText', {
        configurable: true,
        enumerable: textGetter.enumerable,
        get() {
          const state = watched.get(this);
          if (!state) return textGetter.get.call(this);
          // Not handed out in pieces: a piece cannot be pruned.
          if (this.readyState !== 4) return '';
          const raw = textGetter.get.call(this);
          return typeof raw === 'string' && raw ? pruned(state, raw) : raw;
        },
      });
      Object.defineProperty(proto, 'response', {
        configurable: true,
        enumerable: responseGetter.enumerable,
        get() {
          const state = watched.get(this);
          const value = responseGetter.get.call(this);
          if (!state) return value;
          if (typeof value === 'string') return this.readyState === 4 ? (value ? pruned(state, value) : value) : '';
          if (this.readyState === 4 && this.responseType === 'json' && value && typeof value === 'object' && !state.walked) {
            state.walked = true;
            pruneData(value);
          }
          return value;
        },
      });
    });

    part('page data', () => {
      // The first page of a visit arrives inside the HTML, in these variables. On the mobile
      // site ytInitialData is first set to JSON text and parsed by the next script.
      function clean(value) {
        if (typeof value === 'string') return value.length > 400 && value.charCodeAt(0) === 123 ? pruneString(value) : value;
        if (value && typeof value === 'object') pruneData(value);
        return value;
      }
      for (const name of ['ytInitialData', 'ytInitialPlayerResponse', 'playerResponse']) {
        const existing = Object.getOwnPropertyDescriptor(window, name);
        if (existing && !existing.configurable) continue;
        let current = existing && 'value' in existing ? clean(existing.value) : undefined;
        Object.defineProperty(window, name, {
          configurable: true,
          enumerable: true,
          get() {
            return current;
          },
          set(value) {
            try {
              current = clean(value);
            } catch (error) {
              current = value;
            }
          },
        });
      }
    });
  }

  // ---- Shorts: every way in leads to the normal player

  if (settings.hideShorts) {
    part('Shorts navigation', () => {
      function watchCommand(id, old) {
        const command = {
          commandMetadata: { webCommandMetadata: { url: '/watch?v=' + id, webPageType: 'WEB_PAGE_TYPE_WATCH', rootVe: 3832 } },
          watchEndpoint: { videoId: id },
        };
        if (old && old.clickTrackingParams) command.clickTrackingParams = old.clickTrackingParams;
        return command;
      }

      /** Null when the target is fine; else where to go instead, as an address and a command. */
      function rewrite(href, endpoint) {
        const reel = endpoint && endpoint.reelWatchEndpoint;
        let target = shortsTarget(href);
        if (reel && typeof reel.videoId === 'string' && /^[A-Za-z0-9_-]{6,20}$/.test(reel.videoId)) {
          target = '/watch?v=' + reel.videoId;
        } else if (reel && !target) {
          target = '/';
        }
        if (!target) return null;
        const id = /^\/watch\?v=([A-Za-z0-9_-]+)/.exec(target);
        return { href: target, endpoint: id ? watchCommand(id[1], endpoint) : null };
      }

      // The site's own router announces where it is about to go, and reads the answer back
      // from the same object. Changing it here changes where the router goes.
      window.addEventListener(
        'navigate',
        safely('Shorts navigation', (event) => {
          const detail = event && event.detail;
          if (!detail || typeof detail !== 'object') return;
          const to = rewrite(detail.href, detail.endpoint);
          if (!to) return;
          detail.href = to.href;
          if (to.endpoint) detail.endpoint = to.endpoint;
          else delete detail.endpoint;
          // The visual-element number of the Shorts page, replaced by the watch page's.
          for (const key in detail) {
            if (detail[key] === 37414) detail[key] = 3832;
          }
          count('Shorts links rewritten');
        }),
        true
      );

      window.addEventListener(
        'click',
        safely('Shorts links', (event) => {
          const target = event.target;
          const link = target && target.closest ? target.closest('a[href]') : null;
          if (!link) return;
          const data = link._data;
          const to = rewrite(link.getAttribute('href'), data);
          if (!to) return;
          link.setAttribute('href', to.href);
          if (data && data.reelWatchEndpoint && to.endpoint) {
            delete data.reelWatchEndpoint;
            data.watchEndpoint = to.endpoint.watchEndpoint;
            data.commandMetadata = to.endpoint.commandMetadata;
          }
        }),
        true
      );

      // Last resort: the router started for a Shorts address anyway, or history holds one.
      const leave = safely('Shorts page', () => {
        const to = shortsTarget(location.pathname + location.search);
        if (to) location.replace(to);
      });
      window.addEventListener(
        'state-navigatestart',
        safely('Shorts navigation', (event) => {
          const detail = event && event.detail;
          const to = detail && rewrite(detail.href, detail.endpoint);
          if (to) location.replace(to.href);
        }),
        true
      );
      window.addEventListener('state-navigateend', leave, true);
      window.addEventListener('popstate', leave, true);
    });
  }

  // ---- Style sheet

  part('style sheet', () => {
    function add() {
      const style = document.createElement('style');
      style.id = 'longform-style';
      style.textContent = styleSheet(settings);
      document.documentElement.appendChild(style);
    }
    if (document.documentElement) {
      add();
      return;
    }
    const waiting = new MutationObserver(() => {
      if (!document.documentElement) return;
      waiting.disconnect();
      part('style sheet', add);
    });
    waiting.observe(document, { childList: true });
  });

  // ---- The video

  function mainVideo() {
    return document.querySelector('#movie_player video') || document.querySelector('video');
  }
  function isPlaying(video) {
    return !!video && !video.paused && !video.ended;
  }
  function onWatchPage() {
    return location.pathname === '/watch';
  }

  const nativeSetMode = window.HTMLVideoElement && HTMLVideoElement.prototype.webkitSetPresentationMode;
  const nativeExitPip = window.Document && Document.prototype.exitPictureInPicture;

  function inPip(video) {
    if (!video) return false;
    return video.webkitPresentationMode === 'picture-in-picture' || document.pictureInPictureElement === video;
  }

  /** Starts picture in picture. Needs a tap, or a command from the app, to be allowed. */
  function enterPip(video) {
    if (!video) return false;
    try {
      // The page may forbid picture in picture on its video. It is the user's video to place.
      if (video.disablePictureInPicture) video.disablePictureInPicture = false;
      video.removeAttribute('disablepictureinpicture');
      const wasPlaying = isPlaying(video);
      if (typeof nativeSetMode === 'function' && typeof video.webkitSupportsPresentationMode === 'function' &&
          video.webkitSupportsPresentationMode('picture-in-picture')) {
        nativeSetMode.call(video, 'picture-in-picture');
      } else if (typeof video.requestPictureInPicture === 'function') {
        const request = video.requestPictureInPicture();
        if (request && request.catch) request.catch((error) => note('Picture in picture did not start: ' + ((error && error.name) || error)));
      } else {
        note('This browser offers no picture in picture for this video');
        return false;
      }
      // The move into the small window can pause the video.
      if (wasPlaying) {
        setTimeout(safely('picture in picture', () => {
          if (video.paused && !video.ended && inPip(video)) {
            const play = video.play();
            if (play && play.catch) play.catch(() => {});
          }
        }), 300);
      }
      return true;
    } catch (error) {
      note('Picture in picture did not start: ' + ((error && error.message) || error));
      return false;
    }
  }

  function leavePip(video) {
    try {
      if (video && video.webkitPresentationMode === 'picture-in-picture' && typeof nativeSetMode === 'function') {
        nativeSetMode.call(video, 'inline');
      } else if (document.pictureInPictureElement && typeof nativeExitPip === 'function') {
        const exit = nativeExitPip.call(document);
        if (exit && exit.catch) exit.catch(() => {});
      }
    } catch (error) {
      note('Picture in picture did not close: ' + ((error && error.message) || error));
    }
  }

  part('picture in picture', () => {
    // The page does not get to close the small window. Its own controls and this script still can.
    if (typeof nativeSetMode === 'function') {
      HTMLVideoElement.prototype.webkitSetPresentationMode = new Proxy(nativeSetMode, {
        apply(target, self, args) {
          if (args[0] === 'inline' && self && self.webkitPresentationMode === 'picture-in-picture') return undefined;
          return Reflect.apply(target, self, args);
        },
      });
    }
    if (typeof nativeExitPip === 'function') {
      Document.prototype.exitPictureInPicture = new Proxy(nativeExitPip, {
        apply() {
          return Promise.resolve();
        },
      });
    }
    // YouTube's player, a moment after it hears that its video is in the small window, asks the
    // video to leave fullscreen, unless the account pays for background play. On an iPhone
    // WebKit counts picture in picture as fullscreen there, and the small window closes.
    // Leaving real fullscreen is still the page's to ask for.
    const videos = window.HTMLVideoElement && HTMLVideoElement.prototype;
    for (const name of ['webkitExitFullscreen', 'webkitExitFullScreen']) {
      const nativeExit = videos && videos[name];
      if (typeof nativeExit !== 'function') continue;
      videos[name] = new Proxy(nativeExit, {
        apply(target, self, args) {
          if (self && self.webkitPresentationMode === 'picture-in-picture') return undefined;
          return Reflect.apply(target, self, args);
        },
      });
    }
  });

  // What the app was last told, so that it is only told about changes.
  let lastMedia = '';
  const reportMedia = safely('media state', () => {
    const video = mainVideo();
    const state = { type: 'media', hasVideo: !!video, playing: isPlaying(video), pip: inPip(video) };
    const key = toJSON(state);
    if (key === lastMedia) return;
    lastMedia = key;
    post(state);
  });

  // When the user last touched the page, and when pause was last pressed on the lock screen.
  // A pause right after either one is the user's own, and is not undone.
  let lastInputAt = 0;
  let lastRemoteAt = 0;
  // Whether the page has taken the lock screen's play button for itself: only then can a start
  // from there be told from one that nobody asked for.
  let pageTakesRemotePlay = false;
  // `active`: the app is in front and takes touches, since `activeAt`. `resignedAt` and
  // `backgroundAt`: when it stopped being so, and when it left the screen; `returnedAt`: when
  // it said it was coming back. `pausedAt` and `pauseWasUsers` are about the last pause of the
  // page's main video. `keepPaused`: the person paused it while the app was off the screen and
  // has not started it since; `startedAt`: when the page heard it start there all the same.
  const life = {
    active: true,
    activeAt: 0,
    resignedAt: 0,
    backgroundAt: 0,
    returnedAt: 0,
    pausedAt: 0,
    pauseWasUsers: false,
    keepPaused: false,
    startedAt: 0,
    autoPip: false,
  };

  /** The person's wish to have the video paused, made while the app was off the screen. */
  function keepPausedIfOffScreen() {
    if (!settings.backgroundPlay || !life.backgroundAt || !pageTakesRemotePlay) return;
    life.keepPaused = true;
    life.startedAt = 0;
  }

  /**
   * The app is on its way back to the screen: it has said so, and it has not been in front for
   * longer than a moment. In that time nothing of the app's can be pressed.
   */
  function comingBack() {
    if (!life.returnedAt || now() - life.returnedAt > 3000) return false;
    return !life.active || now() - life.activeAt < 300;
  }

  function pauseAgain(video) {
    video.pause();
    count('Pauses kept');
  }

  /**
   * The app says that it returns to the screen, or that it is in front again. iOS starts a
   * video again for that, if the video was playing when iOS last looked: that is true of a
   * video this script started again off the screen, also when the person has paused it since.
   * Such a video counts as playing from the moment iOS starts it, before the page hears of the
   * start. A start that the page heard of off the screen more than a moment ago was not iOS's.
   */
  function comeBack(video) {
    if (life.backgroundAt) {
      life.returnedAt = now();
      life.backgroundAt = 0;
    }
    const startedAt = life.startedAt;
    life.startedAt = 0;
    if (!life.keepPaused || !video || video.paused) return;
    if (!life.returnedAt || now() - life.returnedAt > 3000) return;
    if (!startedAt || now() - startedAt < 1000) pauseAgain(video);
    else life.keepPaused = false;
  }

  part('media events', () => {
    for (const type of ['touchend', 'click', 'keydown']) {
      window.addEventListener(type, (event) => {
        if (event.isTrusted) lastInputAt = now();
      }, { capture: true, passive: true });
    }
    // Media events do not bubble, but they can be caught on the way down.
    for (const type of ['play', 'playing', 'pause', 'ended', 'emptied', 'loadedmetadata',
      'webkitpresentationmodechanged', 'enterpictureinpicture', 'leavepictureinpicture']) {
      document.addEventListener(type, safely('media events', (event) => {
        const video = event.target;
        if (!video || video.tagName !== 'VIDEO') return;
        if (type === 'pause') {
          if (video === mainVideo()) {
            life.pausedAt = now();
            // With the app not in front the page takes no touches: an earlier one, however
            // recent, has nothing to do with this pause. The lock screen's buttons still work.
            life.pauseWasUsers = life.keepPaused ||
              (life.active && now() - lastInputAt < 1000) || now() - lastRemoteAt < 1000;
            if (life.pauseWasUsers) keepPausedIfOffScreen();
          }
          showFloatingButton(true);
        }
        if (type === 'play' && life.keepPaused && video === mainVideo() && !video.paused) {
          // Only the start that iOS makes for the app's return is undone (see `comeBack`). Off
          // the screen that start cannot be told yet from one by the small window of picture
          // in picture, whose buttons the page never hears: it stands until the app says that
          // it returns. A start from the lock screen has ended `keepPaused` before it gets
          // here, and any start once the app is in front is somebody's wish: iOS's own player
          // has a play button that the page does not hear either.
          if (life.backgroundAt) life.startedAt = now();
          else if (comingBack()) pauseAgain(video);
          else life.keepPaused = false;
        }
        reportMedia();
      }), true);
    }
  });

  // ---- Playing on when the app is not in front

  if (settings.backgroundPlay) {
    part('background play', () => {
      // The page pauses itself when it is told it is hidden. It is not told.
      function always(proto, name, value) {
        const existing = Object.getOwnPropertyDescriptor(proto, name);
        if (!existing || !existing.configurable) return;
        Object.defineProperty(proto, name, { configurable: true, enumerable: existing.enumerable, get: () => value });
      }
      always(Document.prototype, 'hidden', false);
      always(Document.prototype, 'webkitHidden', false);
      always(Document.prototype, 'visibilityState', 'visible');
      always(Document.prototype, 'webkitVisibilityState', 'visible');
      for (const type of ['visibilitychange', 'webkitvisibilitychange']) {
        window.addEventListener(type, (event) => event.stopImmediatePropagation(), true);
      }

      // After a long time without a touch the page asks "still watching?" and stops. This is the
      // time of the last touch as the page keeps it.
      setInterval(safely('activity', () => {
        if (isPlaying(mainVideo())) window._lact = now();
      }), 60000);

      // The lock screen's buttons arrive through the handlers the page registers for them.
      // Pause or stop there is the person's wish (or the phone's own, for a call). A video that
      // is paused already makes no new pause to notice, so the wish is noted here as well.
      const pausedRemotely = safely('lock screen', () => {
        lastRemoteAt = now();
        const video = mainVideo();
        if (video && video.paused) {
          life.pauseWasUsers = true;
          keepPausedIfOffScreen();
        }
      });
      // Play, next or previous there: from here on the page starts the video by their wish.
      const startedRemotely = safely('lock screen', () => {
        life.keepPaused = false;
      });
      const before = {
        pause: pausedRemotely,
        stop: pausedRemotely,
        play: startedRemotely,
        nexttrack: startedRemotely,
        previoustrack: startedRemotely,
      };
      const session = window.MediaSession && MediaSession.prototype;
      if (session && typeof session.setActionHandler === 'function') {
        session.setActionHandler = new Proxy(session.setActionHandler, {
          apply(target, self, args) {
            const action = args[0];
            const handler = args[1];
            if (action === 'play') {
              pageTakesRemotePlay = typeof handler === 'function';
              // Without it a start from the lock screen looks like any other start.
              if (!pageTakesRemotePlay) life.keepPaused = false;
            }
            if (typeof handler === 'function' && typeof action === 'string' && own.call(before, action)) {
              const first = before[action];
              const wrapped = function () {
                first();
                return handler.apply(this, arguments);
              };
              return Reflect.apply(target, self, [action, wrapped]);
            }
            return Reflect.apply(target, self, args);
          },
        });
      }
    });
  }

  /**
   * iOS pauses a video with a picture when its app leaves the screen. The audio may go on, so
   * the video is started again. Only that pause is undone: one the user made is theirs, however
   * long ago, and so is one that had already happened when the app was left, or that came
   * later (headphones pulled out, a call, the page's own "still watching?").
   */
  function resumeInBackground() {
    if (!settings.backgroundPlay) return;
    const video = mainVideo();
    if (!video || !video.paused || video.ended) return;
    if (!life.backgroundAt || now() - life.backgroundAt > 8000) return;
    // A muted preview in a list is not something to keep playing.
    if (!onWatchPage() && video.muted) return;
    if (life.pauseWasUsers) return;
    // iOS pauses as the app leaves the screen. Its pause can reach the page a moment before the
    // app's word that it has left, never before the app stopped being in front.
    if (life.pausedAt < Math.max(life.resignedAt, life.backgroundAt - 500)) return;
    // And not long after. In picture in picture iOS pauses only as the phone is locked; a
    // pause there a moment later is the small window's own button, pressed by the person.
    if (life.pausedAt > life.backgroundAt + (inPip(video) ? 700 : 1500)) return;
    let play;
    try {
      play = video.play();
    } catch (error) {
      note('Could not play on in the background: ' + ((error && error.message) || error));
      return;
    }
    if (play && play.then) {
      play.then(
        () => count('Background resumes'),
        (error) => note('Could not play on in the background: ' + ((error && error.name) || error))
      );
    }
  }

  window.addEventListener('longform-command', safely('app command', (event) => {
    const detail = event && event.detail;
    if (!detail || typeof detail.cmd !== 'string') return;
    const video = mainVideo();
    switch (detail.cmd) {
      case 'willResignActive':
        life.active = false;
        life.resignedAt = now();
        life.returnedAt = 0;
        // A video that plays as the app is left was not left paused by anybody.
        if (video && !video.paused) life.keepPaused = false;
        if (settings.autoPip && isPlaying(video) && (onWatchPage() || !video.muted) && !inPip(video)) {
          life.autoPip = enterPip(video);
        }
        break;
      case 'didEnterBackground':
        life.backgroundAt = now();
        life.returnedAt = 0;
        resumeInBackground();
        break;
      case 'resumeIfInterrupted':
        resumeInBackground();
        break;
      case 'willEnterForeground':
        comeBack(video);
        break;
      case 'didBecomeActive':
        comeBack(video);
        life.active = true;
        life.activeAt = now();
        life.resignedAt = 0;
        // Picture in picture that this script started on the way out ends on the way back in.
        if (life.autoPip) {
          life.autoPip = false;
          if (inPip(video)) leavePip(video);
        }
        break;
      case 'togglePip':
        if (inPip(video)) leavePip(video);
        else enterPip(video);
        break;
      default:
        break;
    }
    reportMedia();
  }));

  // ---- The picture in picture button

  let floatingTimer = 0;
  function showFloatingButton(stay) {
    const button = document.getElementById('longform-pip');
    if (!button || !button.classList.contains('longform-floating')) return;
    button.classList.add('longform-show');
    clearTimeout(floatingTimer);
    if (stay && !isPlaying(mainVideo())) return;
    floatingTimer = setTimeout(() => button.classList.remove('longform-show'), 3500);
  }

  if (settings.pipButton) {
    part('picture in picture button', () => {
      const SVG = 'http://www.w3.org/2000/svg';
      function makeButton() {
        const button = document.createElement('button');
        button.id = 'longform-pip';
        button.type = 'button';
        button.className = 'icon-button';
        button.setAttribute('aria-label', 'Picture in picture');
        const icon = document.createElementNS(SVG, 'svg');
        icon.setAttribute('viewBox', '0 0 24 24');
        icon.setAttribute('aria-hidden', 'true');
        const frame = document.createElementNS(SVG, 'path');
        frame.setAttribute('d', 'M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zm0 2v12h16V6H4z');
        const inset = document.createElementNS(SVG, 'path');
        inset.setAttribute('d', 'M12 11h7v6h-7z');
        icon.appendChild(frame);
        icon.appendChild(inset);
        button.appendChild(icon);
        const act = safely('picture in picture button', (event) => {
          event.preventDefault();
          event.stopPropagation();
          const video = mainVideo();
          if (inPip(video)) leavePip(video);
          else enterPip(video);
        });
        button.addEventListener('click', act);
        // Kept from the player underneath, which would take the touch as "hide the controls".
        for (const type of ['touchstart', 'touchend', 'pointerdown', 'pointerup', 'mousedown', 'mouseup']) {
          button.addEventListener(type, (event) => event.stopPropagation());
        }
        return button;
      }

      // The button sits in the row of YouTube's own player buttons, so it shows and hides with
      // them. The site redraws that row; the button is put back when it has gone.
      const place = safely('picture in picture button', () => {
        let button = document.getElementById('longform-pip');
        const video = onWatchPage() ? mainVideo() : null;
        if (!video) {
          if (button) button.remove();
          return;
        }
        const row = document.querySelector('#player-control-container .player-controls-top');
        const box = row || document.getElementById('player-container-id');
        if (!box) return;
        if (button && button.parentNode === box) return;
        if (!button) button = makeButton();
        button.classList.toggle('longform-floating', !row);
        if (row) row.insertBefore(button, row.firstChild);
        else box.appendChild(button);
      });
      setInterval(place, 1000);
      window.addEventListener('state-navigateend', () => setTimeout(place, 300), true);
      window.addEventListener('touchend', (event) => {
        const target = event.target;
        if (target && target.closest && target.closest('#player-container-id')) showFloatingButton(false);
      }, { capture: true, passive: true });
    });
  }

  // ---- An ad that started anyway

  if (settings.blockAds) {
    part('ad watch', () => {
      let showing = false;
      setInterval(safely('ad watch', () => {
        const player = document.getElementById('movie_player');
        const isAd = !!player && (player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting'));
        if (!isAd) {
          showing = false;
          return;
        }
        if (!showing) {
          showing = true;
          count('Ad breaks skipped');
          note('An ad started; skipping it');
        }
        const video = player.querySelector('video');
        if (video && isFinite(video.duration) && video.duration > 0 && video.currentTime < video.duration - 0.3) {
          video.currentTime = video.duration;
        }
        const skip = player.querySelector(
          '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-container button'
        );
        if (skip) skip.click();
      }), 500);
    });
  }

  if (settings.expose) {
    // For tests only: lets a test read what the engine did. The app never sets this.
    Object.defineProperty(window, '__longform', {
      value: { version: VERSION, settings, counters, notes, core, life, mainVideo, inPip },
    });
  }

  post({ type: 'ready', version: VERSION, page: location.pathname.slice(0, 80) });
})();
