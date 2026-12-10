// The app's blocking rules (WebKit's content-blocker format), checked without WebKit: that they
// keep to the format's small pattern language, and that they stop and let through what they should.
// The app's own tests compile the same file with WebKit.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const path = fileURLToPath(new URL('../../ios/Longform/ContentRules.json', import.meta.url));
const rules = JSON.parse(readFileSync(path, 'utf8'));

/** What WebKit would do with a request for `url` made by a YouTube page. */
function verdict(url) {
  let blocked = false;
  for (const rule of rules) {
    const flags = rule.trigger['url-filter-is-case-sensitive'] ? '' : 'i';
    if (!new RegExp(rule.trigger['url-filter'], flags).test(url)) continue;
    if (rule.action.type === 'block') blocked = true;
    if (rule.action.type === 'ignore-previous-rules') blocked = false;
  }
  return blocked ? 'blocked' : 'allowed';
}

test('the rules keep to what WebKit\'s content blocker understands', () => {
  assert.ok(Array.isArray(rules) && rules.length > 0);
  for (const rule of rules) {
    assert.deepEqual(Object.keys(rule).sort(), ['action', 'trigger']);
    assert.ok(['block', 'ignore-previous-rules'].includes(rule.action.type), rule.action.type);
    assert.deepEqual(Object.keys(rule.action), ['type']);
    for (const key of Object.keys(rule.trigger)) {
      assert.ok(['url-filter', 'url-filter-is-case-sensitive', 'if-domain'].includes(key), key);
    }
    const filter = rule.trigger['url-filter'];
    assert.equal(typeof filter, 'string');
    // No alternation, no counted repeats, no shorthand classes, nothing outside ASCII.
    assert.doesNotMatch(filter, /\||\{|\}|\\[dDwWsSbB]|[^\x20-\x7e]/, filter);
    // "^" only at the start; "$" not at all (none of these rules needs it).
    assert.equal(filter.lastIndexOf('^'), filter.includes('[^') ? filter.lastIndexOf('[^') + 1 : 0, filter);
    assert.ok(filter.startsWith('^https?://'), filter);
    assert.ok(!filter.includes('$'), filter);
    // Only on YouTube's pages: sign-in on Google's own pages is left alone.
    assert.deepEqual(rule.trigger['if-domain'], ['*youtube.com']);
  }
});

test('requests that exist only for ads are stopped', () => {
  for (const url of [
    'https://ad.doubleclick.net/ddm/trackimp/N1234.5678;dc_trk_aid=1',
    'https://googleads.g.doubleclick.net/pagead/viewthroughconversion/962985656/?random=1',
    'https://pubads.g.doubleclick.net/gampad/ads?iu=/1234/x',
    'https://securepubads.g.doubleclick.net/tag/js/gpt.js',
    'https://tpc.googlesyndication.com/simgad/123',
    'https://pagead2.googlesyndication.com/pagead/gen_204?id=x',
    'https://www.googleadservices.com/pagead/conversion/1/',
    'https://www.googletagservices.com/tag/js/gpt.js',
    'https://www.google.com/pagead/lvz?evtid=x',
    'https://www.youtube.com/pagead/adview?ai=x',
    'https://m.youtube.com/pagead/interaction/?ai=x',
    'https://m.youtube.com/youtubei/v1/player/ad_break?prettyPrint=false',
    'https://www.youtube.com/api/stats/ads?ver=2&ns=1',
    'https://m.youtube.com/pcs/activeview?xai=x',
    'https://rr2---sn-4g5e6nsz.googlevideo.com/videoplayback?expire=1&ei=x&ctier=L&sparams=expire%2Cei%2Cxpc%2Cctier%2Cmime&sig=x',
  ]) {
    assert.equal(verdict(url), 'blocked', url);
  }
});

test('everything the site needs is let through', () => {
  for (const url of [
    'https://m.youtube.com/',
    'https://m.youtube.com/watch?v=abcdefghijk',
    'https://m.youtube.com/youtubei/v1/player?prettyPrint=false',
    'https://m.youtube.com/youtubei/v1/player/heartbeat?prettyPrint=false',
    'https://m.youtube.com/youtubei/v1/get_watch?prettyPrint=false',
    'https://m.youtube.com/youtubei/v1/log_event?alt=json',
    'https://m.youtube.com/api/stats/watchtime?ns=yt&el=detailpage',
    'https://m.youtube.com/api/stats/qoe?ns=yt&event=streamingstats',
    'https://m.youtube.com/api/stats/atr?ns=yt&ver=2',
    'https://m.youtube.com/ptracking?html5=1&video_id=abcdefghijk',
    'https://m.youtube.com/generate_204',
    'https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.mweb.en_US/m=root',
    'https://rr2---sn-4g5e6nsz.googlevideo.com/videoplayback?expire=1&ei=x&sparams=expire%2Cei%2Cmime&sig=x',
    // A video of the ordinary tier: the parameter is there, the ad tier's value is not.
    'https://rr2---sn-4g5e6nsz.googlevideo.com/videoplayback?expire=1&ctier=A&sparams=expire%2Cxpc%2Cctier%2Cmime',
    'https://i.ytimg.com/vi/abcdefghijk/hqdefault.jpg',
    'https://yt3.ggpht.com/ytc/x=s88',
    'https://www.gstatic.com/youtube/img/x.png',
    'https://fonts.googleapis.com/css2?family=Roboto',
    'https://www.google.com/js/th/x.js',
    'https://www.google.com/recaptcha/api.js',
    'https://accounts.google.com/ServiceLogin?service=youtube',
    'https://play.google.com/log?format=json',
    'https://jnn-pa.googleapis.com/$rpc/google.internal.waa.v1.Waa/GenerateIT',
    // The two requests whose failure the site reads as "an ad blocker is here".
    'https://googleads.g.doubleclick.net/pagead/id',
    'https://googleads.g.doubleclick.net/pagead/id?slf_rd=1',
    'https://static.doubleclick.net/instream/ad_status.js',
    // An address that merely mentions an ad host is not on that host.
    'https://m.youtube.com/redirect?q=https%3A%2F%2Fad.doubleclick.net%2Fx',
    'https://example.com/?next=.doubleclick.net/x',
    'https://notdoubleclick.net/x',
    'https://doubleclick.net.example.com/x',
  ]) {
    assert.equal(verdict(url), 'allowed', url);
  }
});
