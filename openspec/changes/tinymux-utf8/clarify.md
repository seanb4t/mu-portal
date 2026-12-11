# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The ask also said to read the sources of each supported server first. If one cannot take UTF-8, the work stops for a report. Claude stopped and reported on 2026-12-11. The pinned TinyMUX tag cannot read input after an accept of UTF-8 on a host where `char` is unsigned. The owner answered the questions below in the same session. The engram record `6bhpnx8nx5` holds the TinyMUX finding.

## Questions

### Q1: The pinned TinyMUX tag fails in UTF-8 on Linux aarch64, which includes the live test image on an Apple Silicon Mac. Does the change still make UTF-8 the character set of `tinymux`?

**Answer:** Yes. The change makes UTF-8 the character set of `tinymux` and moves the live TinyMUX image to a commit of `master` that holds the fix. The proposal names the setting `charset = "iso-8859-1"` for a game on an older TinyMUX on such a host.

### Q2: Can mu detect the failure, to set the character set by itself or to warn the user?

**Answer:** Claude reported that mu cannot detect it from the protocol. MSSP gives no version and no CPU. A silent game after the login is the only sign. The owner chose a warning in a follow-up issue (#431), and no automatic fallback.

### Q3: How does the live TinyMUX image pin a commit of `master`?

**Answer:** Claude proposed to keep the tag and patch the one line in the Dockerfile. The owner chose a commit pin with a `git-refs` custom manager in `renovate.json`. The owner asked why this image does it another way than the RhostMUSH image does.
