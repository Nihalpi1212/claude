# PKG-port-B7: Manage Missing Fonts, Font Preview Size › None; the sample text choice waits (group BT, package 7)

Spec: PORTS-B.md rows 8, 9, 10; REBASE-BT.md "B7" (wins where they differ).
Tree: `claude/pigment-photocraft` on top of 09f0c351 (B6). CI before starting: the newest finished run (B5's
8615456c) was `cancelled` (superseded by the B6 pushes), the one before (990d597a, B5) green; B6's two runs were still
running, so nothing to fix first. REBASE-BT's B7 places were checked against the tree: `type_extra_cmds.rs`
`style_font_missing` 824, `missing_fonts` 861, `replace_fonts` 905, `resolve_missing` 951, specs 1091/1097 (unchanged);
`menu_catalog.rs` Font Preview Size rows 521 to 525 (REBASE said 519; groups A/P/FU moved them two lines), Replace All
/ Resolve rows 533/534; `dispatch.rs` 51/127/294; `fonts.rs` `font_state` 113; `dialogs.rs` `TAKERS` with B5's taker
last; `open_prompt.rs:360 open`; `invoke_type_command` 651 with B5's and B6's arms.

(draft, filled in at the end)
