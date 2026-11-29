# PKG-port-B10: Blur Gallery Effects (Bokeh), Motion Effects (strobe) and Noise (PORTS-B row 23)

Built by the second package of group BR1, on `claude/pigment-photocraft` after `84f47c0` (B9). Read with
PORTS-B row 23 and REBASE-BR1 "B10"; this follows REBASE-BR1's adjusted plan (wrapper variant, flat keys).

## CI at the start

`gh run list --branch claude/pigment-photocraft` at start (~03:00 UTC Nov 29): newest finished run was B8's engine
(3e2966e) **success**; B8's interface (a418c29) cancelled (superseded, not red); group BT's review (dada9d7) and B9
(84f47c0) in progress / pending. Nothing red to fix first. CI_STATUS_PLACEHOLDER

## REBASE-BR1 line numbers checked against the tree at 84f47c0

- `algo/src/lib.rs`: the variants 526-545, `label` 781-785, `halo_ext` 836-839, `kernel` 1040-1046: still right.
- `engine/src/filters_ext.rs`: the hook line was 239 (`Some((_, build)) => Some(build(p)),`), notations 829-858: right.
- `ui-egui/src/dialogs/filter_dialog.rs`: the `blur_pins::scale_for_proxy` call is at **1191** now (REBASE said
  1184); `filter_dialog/rows.rs::custom_rows` at 56, the blur gallery arm at 64-68: right.

## What was built

(see below; filled in at the end)
