# Longform for iPhone and iPad

YouTube's own mobile site in an app of your own, with four changes:

* **No ads.** None before a video, none in the middle, none between the results.
* **No Shorts.** No shelves, no Shorts tab, no Shorts button, and a link to a Short opens as an
  ordinary video.
* **Picture in picture.** A button on the player, and optionally by itself when you leave the app.
* **Background play.** The sound goes on when you switch apps or lock the phone.

It looks like YouTube because it is YouTube: the app loads `m.youtube.com` and changes the data
the page receives. Your account, subscriptions, history, comments and search work as they do on the
site. The app has its own name and icon, and is not made by or connected with YouTube or Google.

## Before you install: do you need this?

**Brave** (free, in the App Store) already blocks YouTube's ads and has background play and
picture in picture, with nothing to sideload and nothing to renew every week. It does not remove
Shorts unless you add filter lists for that yourself. If Shorts are not what bothers you, use Brave.

## What has been checked, and what has not

| | How | Result |
|---|---|---|
| The filter's logic | Unit tests on data shaped like YouTube's (`engine/test/core.test.mjs`) | passes |
| The filter in real browsers | Chromium and WebKit against a stand-in site that enforces the same rules as YouTube's pages (`engine/test/page.test.mjs`) | passes |
| The filter on the real site | `npm run live`: real `m.youtube.com` in Chromium. Real Shorts shelves are removed from real pages; ad entries added to real responses are removed; the real page accepts the rewritten data | passes |
| The app | Compiles with Xcode 16.4, 26 and 27; its tests run in an iPhone and an iPad simulator of iOS 18.5, of iOS 26.5 and of iOS 27.0, including the filter inside a real web view and WebKit compiling the blocking rules | passes |
| Fullscreen on an iPad | In those iPad simulators a page takes the whole screen and gives it back, and the app's page is where it was | passes |
| Which pause is undone, which is kept | The rules of background play, against a stand-in video in Chromium and WebKit. What iOS itself does as an app leaves the screen and returns was read from WebKit's source for iOS 18, 26 and 27 | passes; **not tried on a phone** |
| The small window staying open | YouTube's player closes picture in picture a moment after it opens, unless the account pays for Premium. The calls it does that with were read from its script and from WebKit's source, and the filter refuses them, against a stand-in video | passes; **not tried on a phone** |
| **On a real iPhone** | Picture in picture, background sound, the lock screen controls, fullscreen, signing in to a Google account | **not checked** |
| **iOS 16 and 17** | The app is built for iOS 16.0 and later. GitHub's machines have no simulators that old | **not checked** |
| **Real video ads** | YouTube serves none to an automated, signed-out browser. The filter removes the ad fields that other blockers remove on the mobile site, and the tests add such fields to real responses | **not seen live** |

The first thing to do after installing is to try the last three rows yourself.

## Install

### A. With a Mac

1. Install Xcode from the App Store, and [Homebrew](https://brew.sh) if you don't have it.
2. In Terminal:
   ```bash
   brew install xcodegen
   cd longform/ios
   xcodegen generate
   open Longform.xcodeproj
   ```
3. In Xcode, click the **Longform** project, then **Signing & Capabilities**: tick
   *Automatically manage signing* and choose your **Team** (sign in with your free Apple ID under
   Xcode > Settings > Accounts). If it complains about the bundle identifier, change
   `com.longform.personal.app` to something unique.
4. Plug in your iPhone, select it as the run destination, press **Run**.
   On the phone: Settings > Privacy & Security > Developer Mode (turn on), and after the first
   install, Settings > General > VPN & Device Management > trust your developer profile.

With a free Apple ID the app stops opening after 7 days; press Run again to renew it. A paid
developer account removes that limit.

### B. Without a Mac

Every push builds an unsigned copy of the app, which a sideloading tool signs with your own Apple
ID and installs.

1. Download `Longform-unsigned.ipa` from the newest **Longform** release on this repository's
   **Releases** page. Or, for a build of a later commit: open this repository's **Actions** tab, choose the **Longform** workflow and its
   latest green run. Under **Artifacts**, download `Longform-unsigned-ipa` (you have to be signed in
   to GitHub) and unzip it: inside is `Longform-unsigned.ipa`. Artifacts are deleted after a while
   (90 days unless the repository says otherwise); **Run workflow** builds a fresh one.
2. Install it with one of these, following the tool's own instructions:
   * [Sideloadly](https://sideloadly.io) (Windows, macOS): drag the `.ipa` in, enter your Apple ID.
   * [AltStore](https://altstore.io) (Windows, macOS): install AltStore on the phone, then open the
     `.ipa` in it.
   * [SideStore](https://sidestore.io): like AltStore, and renews on the phone itself after the
     first setup.
3. On the phone, turn on Developer Mode and trust your profile, as in step 4 above.

The same 7 days apply with a free Apple ID; these tools can renew the app for you. A free Apple ID
also allows only three sideloaded apps at a time.

### C. With no computer at all (experimental)

The filter is also a userscript for Safari. It gives you the pages without ads and Shorts and the
picture in picture button, in Safari, on `m.youtube.com`. Whether the sound goes on in the
background there is up to Safari.

1. Install a userscript manager for Safari from the App Store and allow it on `youtube.com`.
2. Add `engine/longform.user.js` from this repository to it.

This route has not been tried. The script has to run inside the page itself, before the page's own
scripts, and whether a userscript manager can do that on YouTube in current Safari is not known.

## Using it

* **Settings**: hold two fingers on the page for a moment, or touch and hold the app's icon on the
  Home Screen and choose *Settings*. The app says so once, at first launch.
* **Picture in picture**: the button with two rectangles at the top of the player's controls. Tap
  the video to show the controls.
* **Background play**: start a video and leave the app or lock the phone. The picture stops; the
  sound goes on. A video that you paused, in the app, in Control Centre or on the lock screen,
  stays paused, also when you come back to the app, and so does one that had already stopped
  when you left.
* **Fullscreen**: YouTube's own button. On an iPhone it opens iOS's video player, as it does in
  Safari; on an iPad the page itself takes the screen.
* **Links**: `longform://watch?v=<id>` and `longform://open?url=<a YouTube link>` open in the app,
  for use from the Shortcuts app.
* Each of the four changes has its own switch. A switch takes effect when you close the settings;
  the page reloads.

## When YouTube changes its site

YouTube changes its pages often, and one day Shorts or ads will get through again. The filter is
one file, `engine/longform.user.js`, and the app can fetch a newer one without being reinstalled.

* In the settings, **Look for newer rules** downloads that file from this repository's default
  branch and uses it if its version is higher than the one in the app. Until this work is merged
  into the default branch, there is nothing there to find: put the branch's own address in
  **Rules address** instead.
* The file runs inside YouTube's pages, also while you are signed in. Only ever point the app at an
  address you control.
* When changing the file, raise the version in both places at its top (`@version` and `VERSION`).
* `npm run live` says whether the filter still fits the real site.

## Limits

* YouTube's terms do not allow blocking its ads, and YouTube has at times refused to play videos
  for people it believes are doing so. The filter removes the notices it knows of. If it worries
  you, use the app signed out.
* Not included: downloads, skipping sponsored segments, casting to a television other than through
  AirPlay.
* Signing in works for accounts that sign in on Google's own pages. An account of a company or
  a school that signs in on that organisation's page is sent to Safari, and cannot be signed in
  to in the app.
* The app does not remember where you were. When iOS has closed it in the background, it opens on
  YouTube's home page again; when iOS has closed only the page, the page is loaded again from its
  start.
* iOS pauses a video as its app leaves the screen, and the app undoes that one pause. It cannot
  tell that pause from another one the phone makes in the same second or so: pull out wired
  headphones just as you lock the phone, and the sound comes back.
* Read from WebKit's source, and not tried on a phone: once the sound has gone on off the screen,
  iOS 18 and iOS 26 no longer pause that video for a phone call, Siri or another app's sound,
  as they do in Safari. What you then hear, and where the video is afterwards, is not known.
  iOS 27 asks the page to pause instead.
* In picture in picture, locking the phone pauses the video, and the app starts it again like
  any other. A pause made in the small window stays, except in the first moment after you have
  left the app.
* The app keeps no data of its own and sends nothing anywhere. Cookies and site data are YouTube's,
  kept by the system's web view; **Sign out and erase site data** in the settings removes them.

## Working on it

```bash
cd longform
npm ci
npx playwright install chromium webkit
npm test
```

`LONGFORM_BROWSERS=chromium,webkit npm test` runs the browser tests in both.
`npm run live` runs the filter against the real site; YouTube limits automated visitors, and the
check says so when it is turned away.

| Path | What |
|---|---|
| `engine/longform.user.js` | The filter: one file, injected by the app and usable as a userscript |
| `engine/test/` | Tests of its logic, and of the whole file in real browsers against a stand-in site |
| `engine/live/check.mjs` | The same file against the real site |
| `ios/Longform/` | The app: a web view, the settings screen, the blocking rules |
| `ios/LongformTests/` | The app's tests, run in a simulator |
| `ios/project.yml` | The Xcode project, generated with XcodeGen |
| `../.github/workflows/longform.yml` | Runs all of the above on every push and builds the `.ipa` |
