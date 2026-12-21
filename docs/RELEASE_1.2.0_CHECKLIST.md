# LibreToon 1.2.0 — UI & Workflow Edition · release checklist

## Prepared locally

- [x] Final identity and numeric version 1.2.0.
- [x] UI audit implementation, shared/group masks and native Wayland input collected in release notes.
- [x] Closing fixes and dependency security updates implemented.
- [x] RustSec reviewed; remaining maintenance advisories disclosed.
- [x] GitHub notes and Discord announcement drafted in English.
- [x] Final regression/build evidence recorded in [the review](RELEASE_1.2.0_REVIEW.md).

## Before public distribution

- [ ] Build/test actual Windows, macOS and Linux packages from the final source revision.
- [ ] Exercise launch, save/recovery, masks, storyboard audio/PDF/video export and update flow in those packages.
- [ ] Validate a physical tablet on GNOME/Mutter, or retain the explicit unverified-hardware limitation.
- [ ] Run current package security gates on the actual payloads. Unit tests with mocked scanners are not a malware scan.
- [ ] Verify signing/notarization status and generated checksums without claiming checks that were not performed.
- [ ] Review remaining maintenance advisories and platform limitations in the final notes.
- [ ] Publish/tag/upload only with the user's explicit instruction; paste the prepared announcements with actual release links.
