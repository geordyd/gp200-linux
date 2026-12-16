# Changelog

Changes to GP200 Linux are recorded here.

## 0.2.2 — 2026-12-16 (preview)

First published release of the 0.2 series; it includes everything listed under 0.2.0 and 0.2.1.

- Fix a timing race in a firmware coordinator test that stopped the 0.2.1 release run. The updater code is unchanged.

## 0.2.1 — 2026-12-16 (not published)

The `v0.2.1` tag exists, but a test failed in its release run and no release or packages were published.

- Fix release packaging: add the pinned upstream license notices for the updated AccessKit and egui crates.
- Keep the local notes caption in view with taller text fields.

## 0.2.0 — 2026-12-16 (not published)

The `v0.2.0` tag exists, but its packaging step failed and no release or packages were published.


- Full UI redesign: the new "Pulse" look with card layouts, and a new application logo.
- Dependency updates: eframe 0.37, zip 9, sha2 0.11, serde_json, rustix, and the GitHub Actions used by CI and the release workflow.
- Test stability fixes for the GUI fixtures and firmware coordinator/backup tests (timing and temp-directory races).

## 0.1.1 — 2026-10-14 (preview)

- Fix pedal connection after reboot on filesystems such as Btrfs whose device numbers can change. Completed firmware recovery history now checks retained files against the currently opened registry filesystem, keeping inode, content, journal and complete-set validation. Live recovery identity checks and unresolved-attempt blocking remain enforced.

## 0.1.0 — 2026-10-14 (preview)

- Native Rust/egui Linux editor with an English interface, dark/light/system themes and adjustable scale.
- Lossless preset drafts, Undo/Redo, A/B comparison, preset diffs, selected settings merge and local draft recovery.
- Revisioned library, native `.prst` import/export, application bundles, device-bank archives and local setlists.
- Explicit USB-MIDI connection, read-only device queries and scoped live preset editing workflows.
- Expression, CTRL, quick-access, FX-loop, global settings and drum-pattern interfaces.
- Local WAV/IR preparation, supported NAM rendering and experimental independent NAM-to-CLO calibration.
- Headless CLI for inspection, local conversion, library/archive work, read-only queries and opt-in support archives.
- Experimental Linux firmware workflow, including a completed GP-200 V1.6.3 → V1.8.2 full-image recovery. Ordinary Linux builds include the updater and its embedded support materials; device operations remain explicitly reviewed.
- AppImage and portable archive release tooling.

Full official-editor parity, complete sound backup/restore, physical IR/SnapTone transfer, useful CLO tonal quality and broader device/version coverage remain open.
