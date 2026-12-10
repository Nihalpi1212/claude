// Loads the engine the way neither of its hosts does: as plain functions, with no page.
// The file exports its core when there is a `module` and no `window`.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const enginePath = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'longform.user.js');
export const engineSource = fs.readFileSync(enginePath, 'utf8');
export const configMarker = '/*__LONGFORM_CONFIG__*/{}';

const holder = { exports: {} };
new Function('module', engineSource)(holder);
export const core = holder.exports;

/** The engine as the app injects it: the marker replaced by settings. */
export function engineWith(settings) {
  return engineSource.replace(configMarker, JSON.stringify(settings));
}
