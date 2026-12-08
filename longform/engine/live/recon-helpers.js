// Summarisers shared by the page (injected as an init script) and by Node (run with vm).
// Classic script on purpose: it must run unchanged in both places.
(function (root) {
  'use strict';

  function walk(obj, visit, maxNodes) {
    var stack = [[obj, '']];
    var n = 0;
    while (stack.length && n < maxNodes) {
      var item = stack.pop();
      var v = item[0];
      var p = item[1];
      if (!v || typeof v !== 'object') continue;
      n++;
      if (Array.isArray(v)) {
        for (var i = v.length - 1; i >= 0; i--) stack.push([v[i], p + '[]']);
        continue;
      }
      var keys = Object.keys(v);
      for (var j = 0; j < keys.length; j++) {
        var k = keys[j];
        visit(k, v[k], p);
        stack.push([v[k], p ? p + '.' + k : k]);
      }
    }
    return n;
  }

  function top(h, limit) {
    var out = {};
    Object.keys(h)
      .sort(function (a, b) { return h[b] - h[a] || (a < b ? -1 : 1); })
      .slice(0, limit)
      .forEach(function (k) { out[k] = h[k]; });
    return out;
  }

  function rendererHist(obj) {
    var h = {};
    walk(obj, function (k) {
      if (/(Renderer|ViewModel)$/.test(k)) h[k] = (h[k] || 0) + 1;
    }, 400000);
    return top(h, 140);
  }

  var INTERESTING = /reel|shorts|^ad[A-Z_]|[a-z]Ad[A-Z]|[a-z]Ads?$|^ads?$|promoted|sparkles|masthead|adSlot|enforcement|mealbar|upsell/;

  function interestingPaths(obj) {
    var h = {};
    walk(obj, function (k, v, p) {
      if (INTERESTING.test(k)) {
        var full = (p ? p + '.' : '') + k;
        if (full.length > 230) full = '…' + full.slice(-230);
        h[full] = (h[full] || 0) + 1;
      }
    }, 400000);
    return top(h, 70);
  }

  function clip(v, n) {
    try {
      var s = typeof v === 'string' ? v : JSON.stringify(v);
      return s == null ? s : (s.length > n ? s.slice(0, n) + '…(' + s.length + ')' : s);
    } catch (e) { return 'unserialisable: ' + e; }
  }

  function summarizePlayer(pr) {
    if (!pr || typeof pr !== 'object') return null;
    var ps = pr.playabilityStatus || {};
    var sd = pr.streamingData || {};
    var out = {
      keys: Object.keys(pr),
      status: ps.status,
      reason: clip(ps.reason || (ps.errorScreen && ps.errorScreen), 300),
      playabilityKeys: Object.keys(ps),
      videoId: pr.videoDetails && pr.videoDetails.videoId,
      isLive: pr.videoDetails && pr.videoDetails.isLiveContent,
      lengthSeconds: pr.videoDetails && pr.videoDetails.lengthSeconds,
      streamingDataKeys: Object.keys(sd),
      formats: Array.isArray(sd.formats) ? sd.formats.length : 0,
      adaptiveFormats: Array.isArray(sd.adaptiveFormats) ? sd.adaptiveFormats.length : 0,
      firstFormatKeys: sd.adaptiveFormats && sd.adaptiveFormats[0] ? Object.keys(sd.adaptiveFormats[0]) : null,
      hasHls: !!sd.hlsManifestUrl,
      hasServerAbr: !!sd.serverAbrStreamingUrl,
      adPlacements: Array.isArray(pr.adPlacements) ? pr.adPlacements.length : (pr.adPlacements === undefined ? 'absent' : typeof pr.adPlacements),
      playerAds: Array.isArray(pr.playerAds) ? pr.playerAds.length : (pr.playerAds === undefined ? 'absent' : typeof pr.playerAds),
      adSlots: Array.isArray(pr.adSlots) ? pr.adSlots.length : (pr.adSlots === undefined ? 'absent' : typeof pr.adSlots),
      adBreakHeartbeatParams: pr.adBreakHeartbeatParams === undefined ? 'absent' : clip(pr.adBreakHeartbeatParams, 60),
      adParams: pr.adParams === undefined ? 'absent' : clip(pr.adParams, 60),
      auxiliaryUi: pr.auxiliaryUi ? clip(pr.auxiliaryUi, 500) : 'absent',
      playerConfigKeys: pr.playerConfig ? Object.keys(pr.playerConfig) : null,
      sampleAdPlacement: pr.adPlacements && pr.adPlacements[0] ? clip(pr.adPlacements[0], 1500) : null,
      adPlacementKinds: Array.isArray(pr.adPlacements) ? pr.adPlacements.map(function (a) {
        try {
          var r = a.adPlacementRenderer || {};
          var cfg = r.config && r.config.adPlacementConfig;
          return (cfg && cfg.kind) + '@' + (cfg && cfg.adTimeOffset && cfg.adTimeOffset.offsetStartMilliseconds) + ':' + Object.keys(r.renderer || {}).join(',');
        } catch (e) { return 'err'; }
      }).slice(0, 12) : null,
      sampleAdSlot: pr.adSlots && pr.adSlots[0] ? clip(pr.adSlots[0], 1500) : null,
      samplePlayerAd: pr.playerAds && pr.playerAds[0] ? clip(pr.playerAds[0], 700) : null,
      interesting: interestingPaths(pr)
    };
    return out;
  }

  root.__recon = {
    walk: walk,
    clip: clip,
    rendererHist: rendererHist,
    interestingPaths: interestingPaths,
    summarizePlayer: summarizePlayer
  };
})(typeof globalThis !== 'undefined' ? globalThis : this);
