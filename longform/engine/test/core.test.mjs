// Tests of the engine's core: plain functions on plain data, no browser.
// The data below is shaped like responses captured from m.youtube.com, cut down to what matters.
import test from 'node:test';
import assert from 'node:assert/strict';
import { core, engineSource, configMarker } from './load.mjs';

const BOTH = { ads: true, shorts: true };

// ---- Pieces of YouTube's data

const reel = (id) => ({
  clickTrackingParams: 'x',
  commandMetadata: { webCommandMetadata: { url: '/shorts/' + id, webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
  reelWatchEndpoint: { videoId: id },
});
const watch = (id) => ({
  commandMetadata: { webCommandMetadata: { url: '/watch?v=' + id, webPageType: 'WEB_PAGE_TYPE_WATCH', rootVe: 3832 } },
  watchEndpoint: { videoId: id },
});
const video = (id) => ({ videoWithContextRenderer: { videoId: id, navigationEndpoint: watch(id) } });
const shortsSingleton = (id) => ({
  videoWithContextRenderer: { videoId: id, shouldDisplayAsBigShortsSingleton: true, navigationEndpoint: reel(id) },
});
const shortsLockup = (id) => ({ shortsLockupViewModel: { entityId: id, onTap: { innertubeCommand: reel(id) } } });
const shortsShelf = (...ids) => ({ gridShelfViewModel: { contents: ids.map(shortsLockup) } });
const more = () => ({ continuationItemRenderer: { continuationEndpoint: { continuationCommand: { token: 't' } } } });
const pad = (object) => Object.assign(object, { padding: 'x'.repeat(400) });

const ids = (items, key = 'videoWithContextRenderer') => items.filter((item) => item[key]).map((item) => item[key].videoId);

// ---- Shorts addresses

test('a Shorts address becomes the address of the same video in the normal player', () => {
  const cases = {
    '/shorts/abcdefghijk': '/watch?v=abcdefghijk',
    '/shorts/abcdefghijk?feature=share': '/watch?v=abcdefghijk',
    '/shorts/abcdefghijk?t=42': '/watch?v=abcdefghijk&t=42',
    '/shorts/abcdefghijk?si=x&t=1m5s#frag': '/watch?v=abcdefghijk&t=1m5s',
    '/shorts/a-b_c123XYZ/': '/watch?v=a-b_c123XYZ',
    'https://m.youtube.com/shorts/abcdefghijk': '/watch?v=abcdefghijk',
    'https://www.youtube.com/shorts/abcdefghijk?x=1': '/watch?v=abcdefghijk',
    '/shorts': '/',
    '/shorts/': '/',
    '/shorts?x=1': '/',
    '/@SomeChannel/shorts': '/@SomeChannel/videos',
    '/@SomeChannel/shorts/': '/@SomeChannel/videos',
    '/channel/UCabc123/shorts?view=0': '/channel/UCabc123/videos',
    '/c/Name/shorts': '/c/Name/videos',
    '/user/name/shorts': '/user/name/videos',
    '/hashtag/music/shorts': '/hashtag/music',
    'https://m.youtube.com/@x/shorts': 'https://m.youtube.com/@x/videos',
  };
  for (const [from, to] of Object.entries(cases)) assert.equal(core.shortsTarget(from), to, from);
});

test('other addresses are left alone', () => {
  const others = [
    '/', '/watch?v=abcdefghijk', '/results?search_query=shorts', '/@shorts', '/@x/videos', '/feed/subscriptions',
    '/shortsomething', '/playlist?list=PLshorts', '/watch?v=abc&list=/shorts/x', 'https://example.com/shorts/abcdefghijk',
    '/shorts/has spaces', '/shorts/toolongtoolongtoolongtoolong', '', null, undefined, 42, {},
  ];
  for (const url of others) assert.equal(core.shortsTarget(url), null, String(url));
});

test('commands that open the Shorts player are recognised', () => {
  assert.equal(core.isReelCommand(reel('abcdefghijk')), true);
  assert.equal(core.isReelCommand({ commandMetadata: { webCommandMetadata: { url: '/shorts/abc' } } }), true);
  assert.equal(core.isReelCommand({ commandMetadata: { webCommandMetadata: { webPageType: 'WEB_PAGE_TYPE_SHORTS' } } }), true);
  assert.equal(core.isReelCommand(watch('abcdefghijk')), false);
  assert.equal(core.isReelCommand(null), false);
  assert.equal(core.isReelCommand('reelWatchEndpoint'), false);
});

// ---- Shorts in lists

test('search results: Shorts shelves and single Shorts go, videos stay in order', () => {
  const response = {
    responseContext: { preloadMessageNames: ['shortsLockupViewModel'] },
    onResponseReceivedCommands: [{
      appendContinuationItemsAction: {
        targetId: 'search-feed',
        continuationItems: [
          { itemSectionRenderer: { contents: [video('v1'), shortsShelf('s1', 's2', 's3'), shortsSingleton('s4'), video('v2')] } },
          { itemSectionRenderer: { contents: [shortsShelf('s5')] } },
          more(),
        ],
      },
    }],
  };
  const removed = core.pruneTree(response, BOTH, {});
  const items = response.onResponseReceivedCommands[0].appendContinuationItemsAction.continuationItems;
  assert.equal(items.length, 2, 'the section that held only a Shorts shelf is gone');
  assert.deepEqual(ids(items[0].itemSectionRenderer.contents), ['v1', 'v2']);
  assert.ok(items[1].continuationItemRenderer, 'the "load more" marker stays');
  assert.equal(removed.ads, 0);
  assert.equal(removed.shorts, 8, 'four Shorts in shelves, two emptied shelves, one single Short, one emptied section');
  assert.deepEqual(response.responseContext.preloadMessageNames, ['shortsLockupViewModel'], 'not walked');
  assert.doesNotMatch(JSON.stringify(response.onResponseReceivedCommands), /reelWatchEndpoint/);
});

test('home grid: a Shorts shelf, a Short in a cell and an ad in a cell go with their wrappers', () => {
  const response = {
    contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { selected: true, content: { richGridRenderer: { contents: [
      { richItemRenderer: { content: video('v1') } },
      { richSectionRenderer: { content: { richShelfRenderer: { title: 'Shorts', contents: [
        { richItemRenderer: { content: shortsLockup('s1') } },
        { richItemRenderer: { content: shortsLockup('s2') } },
      ] } } } },
      { richItemRenderer: { content: { adSlotRenderer: { adSlotMetadata: {} } } } },
      { richItemRenderer: { content: shortsLockup('s3') } },
      { richSectionRenderer: { content: { statementBannerRenderer: { title: 'Try Premium' } } } },
      { richItemRenderer: { content: video('v2') } },
      more(),
    ] } } } }] } },
  };
  const removed = core.pruneTree(response, BOTH, {});
  const grid = response.contents.singleColumnBrowseResultsRenderer.tabs[0].tabRenderer.content.richGridRenderer.contents;
  assert.deepEqual(grid.map((cell) => Object.keys(cell)[0]), ['richItemRenderer', 'richItemRenderer', 'continuationItemRenderer']);
  assert.deepEqual(grid.slice(0, 2).map((cell) => cell.richItemRenderer.content.videoWithContextRenderer.videoId), ['v1', 'v2']);
  assert.equal(removed.ads, 2);
  assert.equal(removed.shorts, 4, 'two cells in the shelf, the emptied shelf, one loose cell');
});

test('channel page: the Shorts tab and the Shorts shelf go, the other tabs stay', () => {
  const tab = (title, url, selected) => ({
    tabRenderer: { title, selected, endpoint: { commandMetadata: { webCommandMetadata: { url } }, browseEndpoint: {} } },
  });
  const response = { page: 'browse', response: { contents: { singleColumnBrowseResultsRenderer: { tabs: [
    Object.assign(tab('Home', '/@x', true), {}),
    tab('Videos', '/@x/videos', false),
    tab('Shorts', '/@x/shorts', false),
    tab('Live', '/@x/streams', false),
  ] } },
  sections: { sectionListRenderer: { contents: [
    { itemSectionRenderer: { contents: [{ reelShelfRenderer: { title: 'Shorts', items: [shortsLockup('s1')] } }] } },
    { shelfRenderer: { title: 'Videos', content: { verticalListRenderer: { items: [{ compactVideoRenderer: { videoId: 'v1', navigationEndpoint: watch('v1') } }] } } } },
    { shelfRenderer: { title: 'Short uploads', content: { verticalListRenderer: { items: [
      { compactVideoRenderer: { videoId: 's2', navigationEndpoint: reel('s2') } },
      { compactVideoRenderer: { videoId: 's3', navigationEndpoint: watch('s3'), thumbnailOverlays: [{ thumbnailOverlayTimeStatusRenderer: { style: 'SHORTS' } }] } },
    ] } } } },
  ] } } } };
  core.pruneTree(response, BOTH, {});
  const tabs = response.response.contents.singleColumnBrowseResultsRenderer.tabs;
  assert.deepEqual(tabs.map((t) => t.tabRenderer.title), ['Home', 'Videos', 'Live']);
  const sections = response.response.sections.sectionListRenderer.contents;
  assert.equal(sections.length, 1);
  assert.equal(sections[0].shelfRenderer.title, 'Videos');
});

test('the open tab is kept even when it is the Shorts tab', () => {
  const tabs = [{ tabRenderer: { title: 'Shorts', selected: true, endpoint: { commandMetadata: { webCommandMetadata: { url: '/@x/shorts' } } } } }];
  core.pruneTree({ tabs }, BOTH, {});
  assert.equal(tabs.length, 1);
});

test('the bottom bar loses its Shorts button', () => {
  const guide = { items: [{ pivotBarRenderer: { items: [
    { pivotBarItemRenderer: { pivotIdentifier: 'FEwhat_to_watch', navigationEndpoint: { browseEndpoint: { browseId: 'FEwhat_to_watch' } } } },
    { pivotBarItemRenderer: { pivotIdentifier: 'FEshorts', navigationEndpoint: reel('abcdefghijk') } },
    { pivotBarItemRenderer: { pivotIdentifier: 'FElibrary', navigationEndpoint: { browseEndpoint: { browseId: 'FElibrary' } } } },
  ] } }] };
  const removed = core.pruneTree(guide, BOTH, {});
  assert.deepEqual(guide.items[0].pivotBarRenderer.items.map((i) => i.pivotBarItemRenderer.pivotIdentifier), ['FEwhat_to_watch', 'FElibrary']);
  assert.deepEqual(removed.names, { pivotBarItemRenderer: 1 });
});

test('the Shorts filter chip of a playlist goes, by its text or by its parameter', () => {
  const chip = (text, params) => ({ chipViewModel: { text, tapCommand: { innertubeCommand: { browseEndpoint: { browseId: 'VL1', params } } } } });
  const chips = [chip('All'), chip('Videos', 'wgYCCAA%3D'), chip('Shorts', 'wgYCGAE%3D'), chip('Kurzvideos', 'wgYCGAE%3D')];
  core.pruneTree({ chipBarViewModel: { chips } }, BOTH, {});
  assert.deepEqual(chips.map((c) => c.chipViewModel.text), ['All', 'Videos']);
});

test('text that merely links to a Short is not a list item and stays', () => {
  const runs = [{ text: 'my short', navigationEndpoint: reel('abcdefghijk') }, { text: ' and more' }];
  const commands = [reel('abcdefghijk')];
  core.pruneTree({ description: { runs }, commands }, BOTH, {});
  assert.equal(runs.length, 2);
  assert.equal(commands.length, 1);
});

test('a feed made only of Shorts stops asking for more after a few empty batches', () => {
  const memory = {};
  const batch = () => ({ onResponseReceivedActions: [{ appendContinuationItemsAction: {
    targetId: 'feed-1', continuationItems: [{ richItemRenderer: { content: shortsLockup('s') } }, more()],
  } }] });
  const left = () => {
    const response = batch();
    core.pruneTree(response, BOTH, memory);
    return response.onResponseReceivedActions[0].appendContinuationItemsAction.continuationItems.length;
  };
  assert.deepEqual([left(), left(), left(), left()], [1, 1, 1, 0], 'the marker survives three empty batches');
  // A batch with a video in it starts the count again.
  const mixed = { appendContinuationItemsAction: { targetId: 'feed-1', continuationItems: [{ richItemRenderer: { content: video('v') } }, more()] } };
  core.pruneTree(mixed, BOTH, memory);
  assert.equal(mixed.appendContinuationItemsAction.continuationItems.length, 2);
  assert.equal(left(), 1);
  // A list that lost its marker asks for nothing more: what comes next under its name is
  // another list, which gets its own three batches.
  assert.deepEqual([left(), left(), left(), left(), left(), left(), left()], [1, 1, 0, 1, 1, 1, 0]);
});

// ---- Ads

test('a player response loses its ads and nothing else', () => {
  const response = {
    playabilityStatus: { status: 'OK' },
    streamingData: { adaptiveFormats: [{ itag: 18, adSlots: 'not an ad field here' }] },
    videoDetails: { videoId: 'abcdefghijk', title: 'adPlacements' },
    adPlacements: [{ adPlacementRenderer: { config: { adPlacementConfig: { kind: 'AD_PLACEMENT_KIND_START' } } } }],
    playerAds: [{ playerLegacyDesktopWatchAdsRenderer: {} }],
    adSlots: [{ adSlotRenderer: {} }],
    adBreakHeartbeatParams: 'Q0FBJTNE',
    auxiliaryUi: { messageRenderers: { upsellDialogRenderer: { title: 'Premium' }, other: { kept: true } } },
    playerConfig: { audioConfig: { loudnessDb: 1 } },
  };
  const removed = core.pruneTree(response, BOTH, {});
  assert.deepEqual(Object.keys(response).sort(), [
    'adBreakHeartbeatParams', 'auxiliaryUi', 'playabilityStatus', 'playerConfig', 'streamingData', 'videoDetails',
  ]);
  assert.deepEqual(response.auxiliaryUi.messageRenderers, { other: { kept: true } });
  assert.equal(response.streamingData.adaptiveFormats[0].adSlots, 'not an ad field here', 'stream data is not walked');
  assert.equal(removed.ads, 4);
  assert.equal(removed.shorts, 0);
});

test('ads between search results and under the player go, with a section they leave empty', () => {
  const response = { contents: { sectionListRenderer: { contents: [
    { itemSectionRenderer: { contents: [{ adSlotRenderer: {} }] } },
    { itemSectionRenderer: { contents: [video('v1'), { adSlotRenderer: {} }, { promotedVideoRenderer: {} }, video('v2')] } },
    { itemSectionRenderer: { contents: [{ brandVideoShelfRenderer: {} }, { primetimePromoRenderer: {} }] } },
  ] } } };
  const removed = core.pruneTree(response, BOTH, {});
  const sections = response.contents.sectionListRenderer.contents;
  assert.equal(sections.length, 1);
  assert.deepEqual(ids(sections[0].itemSectionRenderer.contents), ['v1', 'v2']);
  assert.equal(removed.ads, 7, 'five ads and two emptied sections');
});

test('each switch works alone, and with both off nothing is touched', () => {
  const make = () => ({ adPlacements: [1], items: [shortsLockup('s1'), { adSlotRenderer: {} }, video('v1')] });
  const adsOnly = make();
  assert.deepEqual(pick(core.pruneTree(adsOnly, { ads: true, shorts: false }, {})), { ads: 2, shorts: 0 });
  assert.deepEqual(adsOnly.items.map((i) => Object.keys(i)[0]), ['shortsLockupViewModel', 'videoWithContextRenderer']);
  const shortsOnly = make();
  assert.deepEqual(pick(core.pruneTree(shortsOnly, { ads: false, shorts: true }, {})), { ads: 0, shorts: 1 });
  assert.ok(shortsOnly.adPlacements);
  assert.deepEqual(shortsOnly.items.map((i) => Object.keys(i)[0]), ['adSlotRenderer', 'videoWithContextRenderer']);
  const neither = make();
  assert.deepEqual(pick(core.pruneTree(neither, { ads: false, shorts: false }, {})), { ads: 0, shorts: 0 });
  assert.deepEqual(neither, make());
});

test('with ads left on, a player response inside a watch response is not walked', () => {
  const part = { playerResponse: { items: [shortsLockup('s1')] } };
  core.pruneTree(part, { ads: false, shorts: true }, {});
  assert.equal(part.playerResponse.items.length, 1);
});

test('odd input does no harm', () => {
  for (const value of [null, undefined, 0, 'text', [], {}, [null, 1, 'a', [[]]]]) {
    const copy = JSON.stringify(value);
    assert.deepEqual(pick(core.pruneTree(value, BOTH, {})), { ads: 0, shorts: 0 });
    assert.equal(JSON.stringify(value), copy);
  }
  let deep = {};
  const top = deep;
  for (let i = 0; i < 500; i++) deep = deep.next = { list: [] };
  assert.deepEqual(pick(core.pruneTree(top, BOTH, {})), { ads: 0, shorts: 0 });
});

// ---- Responses as text

test('a walk that fails half way says so, and leaves every list whole', () => {
  const unreadable = () => ({
    get itemSectionRenderer() {
      throw new Error('not readable');
    },
  });
  const data = {
    contents: [
      { itemSectionRenderer: { contents: [{ adSlotRenderer: {} }, video('a')] } },
      unreadable(),
      { itemSectionRenderer: { contents: [{ reelShelfRenderer: { items: [] } }] } },
    ],
  };
  const removed = core.pruneTree(data, BOTH);
  assert.equal(removed.error, 'not readable');
  assert.equal(removed.ads, 1, 'what came before the failure was removed');
  assert.equal(data.contents.length, 3, 'what came after it is still there');
  assert.deepEqual(ids(data.contents[0].itemSectionRenderer.contents), ['a']);

  // An item had already been removed from the very list the failure happened in.
  const list = [{ adSlotRenderer: {} }, video('b'), unreadable(), video('c'), shortsLockup('s')];
  const again = core.pruneTree(list, BOTH);
  assert.equal(again.error, 'not readable');
  assert.equal(list.length, 4, 'one item gone, none twice, none lost');
  assert.deepEqual(ids(list), ['b', 'c']);
  assert.ok(list[3].shortsLockupViewModel, 'the items after the failure were not looked at');
});

test('the watch page response keeps its shape: parts separated by a line break', () => {
  const player = pad({ responseContext: {}, playerResponse: { playabilityStatus: { status: 'OK' }, adPlacements: [{}], playerAds: [{}], videoDetails: { videoId: 'v' } } });
  const next = pad({ responseContext: {}, watchNextResponse: { contents: { results: [
    { itemSectionRenderer: { contents: [{ adSlotRenderer: {} }] } },
    { itemSectionRenderer: { contents: [video('v1'), { reelShelfRenderer: { items: [] } }] } },
  ] } } });
  const text = '[' + JSON.stringify(player) + ',\r\n' + JSON.stringify(next) + ']';
  const needle = core.makeNeedle(BOTH);
  const out = core.pruneText(text, BOTH, needle, {});
  assert.ok(out);
  assert.equal(out.ads, 4);
  assert.equal(out.shorts, 1);
  assert.equal(out.text.split(',\r\n').length, 2, 'still two parts on two lines');
  assert.ok(out.text.startsWith('[{') && out.text.endsWith('}]'));
  const parts = JSON.parse(out.text);
  assert.deepEqual(Object.keys(parts[0].playerResponse), ['playabilityStatus', 'videoDetails']);
  assert.deepEqual(parts[1].watchNextResponse.contents.results.length, 1);
});

test('a response with nothing to remove is not rewritten at all', () => {
  const needle = core.makeNeedle(BOTH);
  const clean = JSON.stringify(pad({ contents: [video('v1'), video('v2')] }));
  assert.equal(core.pruneText(clean, BOTH, needle, {}), null);
  // The word is there, but only as text: parsed, walked, nothing removed.
  const mention = JSON.stringify(pad({ title: 'Shorts', contents: [video('v1')] }));
  assert.equal(core.pruneText(mention, BOTH, needle, {}), null);
  assert.equal(core.pruneText('not json at all ' + 'x'.repeat(400) + '"adSlots"', BOTH, needle, {}), null);
  assert.equal(core.pruneText('{"adSlots":[]}', BOTH, needle, {}), null, 'too short to be a response');
  assert.equal(core.pruneText(undefined, BOTH, needle, {}), null);
});

test('a response behind an anti-hijacking prefix keeps the prefix', () => {
  const body = JSON.stringify(pad({ page: 'browse', response: { items: [shortsLockup('s1'), video('v1')] } }));
  const out = core.pruneText(")]}'\n" + body, BOTH, core.makeNeedle(BOTH), {});
  assert.ok(out.text.startsWith(")]}'\n{"));
  assert.equal(JSON.parse(out.text.slice(5)).response.items.length, 1);
});

test('the quick test on the text follows the switches', () => {
  assert.equal(core.makeNeedle({ ads: false, shorts: false }), null);
  const ads = core.makeNeedle({ ads: true, shorts: false });
  assert.ok(ads.test('{"adPlacements":[]}'));
  assert.ok(ads.test('{"x":{"adSlotRenderer":{}}}'));
  assert.ok(!ads.test('{"reelWatchEndpoint":{}}'));
  assert.ok(!ads.test('{"title":"adPlacements are bad"}'), 'only as a whole quoted word');
  const shorts = core.makeNeedle({ ads: false, shorts: true });
  assert.ok(shorts.test('{"reelWatchEndpoint":{}}'));
  assert.ok(shorts.test('{"style":"SHORTS"}'));
  assert.ok(!shorts.test('{"adPlacements":[]}'));
});

// ---- Settings and the style sheet

test('settings: defaults, and only values of the right type are taken', () => {
  const defaults = core.settingsFrom({});
  assert.deepEqual(defaults, {
    host: 'userscript', blockAds: true, hideShorts: true, backgroundPlay: true, pipButton: true, autoPip: false, debug: false, expose: false,
  });
  assert.deepEqual(core.settingsFrom(null), defaults);
  const given = core.settingsFrom({ host: 'app', blockAds: false, hideShorts: 'no', autoPip: true, unknown: 1 });
  assert.equal(given.host, 'app');
  assert.equal(given.blockAds, false);
  assert.equal(given.hideShorts, true, 'a string is not a switch');
  assert.equal(given.autoPip, true);
  assert.equal('unknown' in given, false);
});

test('the style sheet follows the switches', () => {
  const all = core.styleSheet(core.settingsFrom({ host: 'app' }));
  assert.match(all, /ad-slot-renderer\{display:none !important\}/);
  assert.match(all, /ytm-reel-shelf-renderer\{display:none !important\}/);
  assert.match(all, /vnd\.youtube:/);
  assert.match(all, /VoiceSearch/);
  assert.match(all, /#longform-pip/);
  const none = core.styleSheet(core.settingsFrom({ blockAds: false, hideShorts: false }));
  assert.doesNotMatch(none, /ad-slot-renderer/);
  assert.doesNotMatch(none, /reel-shelf/);
  assert.doesNotMatch(none, /VoiceSearch/, 'only hidden inside the app');
  assert.match(none, /vnd\.youtube:/, '"Open App" is hidden either way');
  // One rule per selector, so that one unknown selector cannot disable the rest.
  for (const line of all.split('\n').filter((l) => l.includes('display:none'))) {
    assert.equal(line.split('{').length, 2, line);
  }
});

// ---- The file itself, as the app reads it

test('the header is one the app accepts, and agrees with the code', () => {
  const head = engineSource.split('\n').slice(0, 80);
  assert.ok(engineSource.includes('// ==UserScript=='));
  const name = head.find((line) => line.startsWith('// @name '));
  assert.match(name, /^\/\/ @name\s+Longform/);
  const version = head.find((line) => line.startsWith('// @version')).replace('// @version', '').trim();
  assert.match(version, /^\d{1,6}(\.\d{1,6}){0,3}$/);
  assert.equal(core.VERSION, version);
  assert.ok(head.some((line) => line.startsWith('// ==/UserScript==')));
  assert.ok(Buffer.byteLength(engineSource) < 2_000_000);
});

test('the settings placeholder is there exactly once', () => {
  assert.equal(engineSource.split(configMarker).length - 1, 1);
  const filled = engineSource.replace(configMarker, JSON.stringify({ host: 'app', debug: true }));
  assert.doesNotThrow(() => new Function('module', filled));
});

test('the code never builds HTML from text (the site enforces Trusted Types)', () => {
  const code = engineSource
    .split('\n')
    .filter((line) => !line.trim().startsWith('//') && !line.trim().startsWith('*') && !line.trim().startsWith('/*'))
    .join('\n');
  for (const banned of [/\.innerHTML\b/, /\.outerHTML\b/, /insertAdjacentHTML/, /document\.write/, /\beval\s*\(/, /new Function/,
    /set(?:Timeout|Interval)\s*\(\s*['"`]/, /\.srcdoc\b/, /createContextualFragment/, /DOMParser/]) {
    assert.doesNotMatch(code, banned);
  }
});

test('the code keeps to what Safari on iOS 16 understands', () => {
  // Look-behind in a regular expression is a syntax error there, and would stop the whole file.
  assert.doesNotMatch(engineSource, /\(\?<[=!]/);
  assert.doesNotMatch(engineSource, /\.at\(-?\d+\)|structuredClone|Object\.hasOwn\b|\.findLast\(|\.toSorted\(|\.replaceAll\(/);
});

function pick(removed) {
  return { ads: removed.ads, shorts: removed.shorts };
}

test('a list of parts is split into its parts however its text is cut up', () => {
  const parts = [
    { a: 'x}]"\\', b: [1, { c: '[{' }], d: 'é"\\\\', e: ' ', f: {} },
    { g: { h: { i: [[], [{}]] } }, j: 'a,\r\nb' },
    { k: 'last' },
  ];
  const text = ' [' + parts.map((part) => JSON.stringify(part)).join(',\r\n') + ']\n';
  // The same cuts on every run: a small generator of numbers, not Math.random.
  let seed = 12345;
  const next = (below) => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return seed % below;
  };
  for (let round = 0; round < 300; round++) {
    const splitter = core.makeSplitter();
    const pieces = [];
    const size = round < 40 ? round + 1 : 0;
    for (let at = 0; at < text.length;) {
      const length = size || 1 + next(30);
      pieces.push(...splitter.feed(text.slice(at, at + length)));
      at += length;
    }
    assert.equal(splitter.held(), '');
    assert.equal(pieces.map((piece) => piece.text).join(''), text, 'nothing is lost or added');
    assert.deepEqual(pieces.filter((piece) => piece.part).map((piece) => JSON.parse(piece.text)), parts);
    assert.equal(pieces.filter((piece) => !piece.part).map((piece) => piece.text).join(''), ' [,\r\n,\r\n]\n');
  }
});

test('a part is handed on when it is complete, and not before', () => {
  const splitter = core.makeSplitter();
  assert.deepEqual(splitter.feed('[{"a":{"b":"}"'), [{ text: '[', part: false }]);
  assert.equal(splitter.held(), '{"a":{"b":"}"');
  assert.deepEqual(splitter.feed('}},\r\n{"c"'), [{ text: '{"a":{"b":"}"}}', part: true }, { text: ',\r\n', part: false }]);
  assert.equal(splitter.held(), '{"c"');
  assert.deepEqual(splitter.feed(':1}]'), [{ text: '{"c":1}', part: true }, { text: ']', part: false }]);
  assert.equal(splitter.held(), '');
  // Values that are not parts go through as they are.
  assert.deepEqual(core.makeSplitter().feed('[1,"{",null]'), [{ text: '[1,"{",null]', part: false }]);
  assert.deepEqual(core.makeSplitter().feed(''), []);
});
