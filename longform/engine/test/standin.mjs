// A stand-in for m.youtube.com: one page and a handful of responses, shaped like the real ones,
// that take data in the same ways the real site does. Served to a real browser by page.test.mjs,
// so the engine can be tested end to end without the network.

const reel = (id) => ({
  commandMetadata: { webCommandMetadata: { url: '/shorts/' + id, webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
  reelWatchEndpoint: { videoId: id },
});
const watch = (id) => ({
  commandMetadata: { webCommandMetadata: { url: '/watch?v=' + id, webPageType: 'WEB_PAGE_TYPE_WATCH', rootVe: 3832 } },
  watchEndpoint: { videoId: id },
});
const video = (id) => ({ videoWithContextRenderer: { videoId: id, navigationEndpoint: watch(id) } });
const lockup = (id) => ({ shortsLockupViewModel: { entityId: id, onTap: { innertubeCommand: reel(id) } } });
const filler = 'x'.repeat(600);

export const playerResponse = {
  responseContext: { filler },
  playabilityStatus: { status: 'OK' },
  streamingData: { adaptiveFormats: [{ itag: 18 }] },
  videoDetails: { videoId: 'abcdefghijk' },
  adPlacements: [{ adPlacementRenderer: { config: { adPlacementConfig: { kind: 'AD_PLACEMENT_KIND_START' } } } }],
  playerAds: [{ playerLegacyDesktopWatchAdsRenderer: {} }],
  adSlots: [{ adSlotRenderer: {} }],
  adBreakHeartbeatParams: 'Q0FBJTNE',
};

export const watchParts = [
  { responseContext: { filler }, playerResponse, responseType: 'PLAYER', subStreamResponseCompleted: true },
  {
    responseContext: { filler },
    watchNextResponse: { contents: { singleColumnWatchNextResults: { results: { results: { contents: [
      { itemSectionRenderer: { contents: [{ adSlotRenderer: {} }] } },
      { itemSectionRenderer: { contents: [video('next1'), { reelShelfRenderer: { items: [lockup('short1')] } }, video('next2')] } },
    ] } } } } },
    responseType: 'WATCH_NEXT',
    subStreamResponseCompleted: true,
  },
];
// The real response is a list with a line break between its parts.
export const watchText = '[' + watchParts.map((part) => JSON.stringify(part)).join(',\r\n') + ']';

export const searchResponse = {
  responseContext: { filler },
  onResponseReceivedCommands: [{ appendContinuationItemsAction: { targetId: 'search-feed', continuationItems: [
    { itemSectionRenderer: { contents: [
      video('found1'),
      { gridShelfViewModel: { contents: [lockup('short2'), lockup('short3')] } },
      { adSlotRenderer: {} },
      { videoWithContextRenderer: { videoId: 'short4', shouldDisplayAsBigShortsSingleton: true, navigationEndpoint: reel('short4') } },
      video('found2'),
    ] } },
    { continuationItemRenderer: {} },
  ] } }],
};

const tab = (title, url, selected) => ({
  tabRenderer: { title, selected, endpoint: { commandMetadata: { webCommandMetadata: { url } }, browseEndpoint: {} } },
});
export const channelPbj = {
  page: 'browse',
  rootVe: '3611',
  response: {
    responseContext: { filler },
    contents: { singleColumnBrowseResultsRenderer: { tabs: [tab('Home', '/@chan', true), tab('Videos', '/@chan/videos', false), tab('Shorts', '/@chan/shorts', false)] } },
  },
};

export const guideResponse = {
  responseContext: { filler },
  items: [{ pivotBarRenderer: { items: [
    { pivotBarItemRenderer: { pivotIdentifier: 'FEwhat_to_watch', navigationEndpoint: { browseEndpoint: { browseId: 'FEwhat_to_watch' } } } },
    { pivotBarItemRenderer: { pivotIdentifier: 'FEshorts', navigationEndpoint: reel('short5') } },
    { pivotBarItemRenderer: { pivotIdentifier: 'FElibrary', navigationEndpoint: { browseEndpoint: { browseId: 'FElibrary' } } } },
  ] } }],
};

export const initialData = {
  responseContext: { filler },
  contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { selected: true, content: { richGridRenderer: { contents: [
    { richItemRenderer: { content: video('home1') } },
    { richSectionRenderer: { content: { richShelfRenderer: { contents: [{ richItemRenderer: { content: lockup('short6') } }] } } } },
    { richItemRenderer: { content: { adSlotRenderer: {} } } },
    { richItemRenderer: { content: video('home2') } },
  ] } } } }] } },
};

// What is not an InnerTube call is none of the engine's business, whatever it says.
export const otherText = JSON.stringify({ adPlacements: [1], note: 'not from YouTube\'s API', filler });

// The page's own script: takes its data the ways the real site was seen to.
const pageScript = `
ytInitialData = JSON.parse(ytInitialData);
window.__seen = { visibility: 0, navigations: [] };
document.addEventListener('visibilitychange', function () { __seen.visibility++; });
document.onvisibilitychange = function () { __seen.visibility++; };
async function readAll(response) {
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let text = '';
  for (;;) {
    const step = await reader.read();
    if (step.done) break;
    text += decoder.decode(step.value, { stream: true });
  }
  return text + decoder.decode();
}
async function run() {
  const post = { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}' };
  const guide = await fetch('/youtubei/v1/guide?prettyPrint=false', post);
  __seen.guide = await guide.json();
  const player = await fetch('/youtubei/v1/player?prettyPrint=false', post);
  __seen.player = JSON.parse(await player.text());
  const watch = await fetch('/youtubei/v1/get_watch?prettyPrint=false', post);
  __seen.watchText = await readAll(watch);
  const search = await fetch(new Request('/youtubei/v1/search?prettyPrint=false', post));
  __seen.searchMeta = { ok: search.ok, status: search.status, url: search.url, type: search.type, redirected: search.redirected, contentType: search.headers.get('content-type') };
  __seen.search = await search.json();
  await new Promise(function (resolve, reject) {
    const request = new XMLHttpRequest();
    request.open('GET', '/@chan?pbj=1');
    request.onreadystatechange = function () {
      if (request.readyState === 3) __seen.pbjPartial = request.responseText;
      if (request.readyState === 4) {
        __seen.pbj = JSON.parse(request.responseText);
        __seen.pbjSame = request.response === request.responseText;
        resolve();
      }
    };
    request.onerror = reject;
    request.send();
  });
  const other = await fetch('/other.json');
  __seen.otherType = other.headers.get('content-type');
  __seen.other = await other.text();
  const missing = await fetch('/youtubei/v1/browse?prettyPrint=false', post);
  __seen.missingStatus = missing.status;
  __seen.done = true;
}
run().catch(function (error) { __seen.error = String((error && error.stack) || error); });
`;

/** The page. `watch` adds a player with a row of controls, as on a watch page. */
export function pageHTML({ controls = true } = {}) {
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Stand-in for the mobile site</title>
<script>
var ytInitialPlayerResponse = ${JSON.stringify(playerResponse)};
var ytInitialData = ${JSON.stringify(JSON.stringify(initialData))};
</script>
<script>${pageScript}</script>
</head>
<body>
<ytm-mobile-topbar-renderer id="header-bar">
  <ytm-button-renderer id="open-app"><a href="vnd.youtube://m.youtube.com/watch?v=abcdefghijk">Open App</a></ytm-button-renderer>
  <div class="ytSearchboxComponentVoiceSearchWrapper" id="voice">mic</div>
</ytm-mobile-topbar-renderer>
<div id="player-container-id" style="position:relative;width:320px;height:180px;background:#000">
  <div id="player"><div id="movie_player" class="html5-video-player"><video playsinline muted></video></div></div>
  <div id="player-control-container">${controls ? '<div class="player-controls-top"><button class="icon-button" id="settings-button">gear</button></div>' : ''}</div>
</div>
<ytm-item-section-renderer><lazy-list>
  <ytm-video-with-context-renderer id="plain-video"><a href="/watch?v=found1">A video</a></ytm-video-with-context-renderer>
  <ytm-video-with-context-renderer id="short-video"><a href="/shorts/abcdefghijk" id="short-link">A Short</a></ytm-video-with-context-renderer>
  <grid-shelf-view-model id="short-shelf"><ytm-shorts-lockup-view-model><a href="/shorts/abcdefghijk">s</a></ytm-shorts-lockup-view-model></grid-shelf-view-model>
  <ad-slot-renderer id="ad">ad</ad-slot-renderer>
</lazy-list></ytm-item-section-renderer>
<ytm-item-section-renderer id="reel-section"><lazy-list><ytm-reel-shelf-renderer>shorts</ytm-reel-shelf-renderer></lazy-list></ytm-item-section-renderer>
<ytm-pivot-bar-renderer>
  <ytm-pivot-bar-item-renderer id="pivot-home"><div class="pivot-bar-item-tab pivot-w2w">Home</div></ytm-pivot-bar-item-renderer>
  <ytm-pivot-bar-item-renderer id="pivot-shorts"><div class="pivot-bar-item-tab pivot-shorts">Shorts</div></ytm-pivot-bar-item-renderer>
</ytm-pivot-bar-renderer>
</body></html>`;
}

/** Answers a request the way the stand-in site does. `null` means "no such thing". */
export function respond(url) {
  const { pathname, search } = new URL(url);
  const json = (value) => ({ contentType: 'application/json; charset=UTF-8', body: typeof value === 'string' ? value : JSON.stringify(value) });
  if (pathname === '/youtubei/v1/guide') return json(guideResponse);
  if (pathname === '/youtubei/v1/player') return json(playerResponse);
  if (pathname === '/youtubei/v1/get_watch') return json(watchText);
  if (pathname === '/youtubei/v1/search') return json(searchResponse);
  if (pathname === '/other.json') return json(otherText);
  if (pathname === '/@chan' && /pbj=1/.test(search)) return json(channelPbj);
  if (pathname.startsWith('/youtubei/')) return null;
  if (pathname === '/favicon.ico') return null;
  return {
    contentType: 'text/html; charset=utf-8',
    // The real site sends this, and so forbids building HTML from text.
    headers: { 'content-security-policy': "require-trusted-types-for 'script'" },
    body: pageHTML({ controls: !/nocontrols/.test(search) }),
  };
}
