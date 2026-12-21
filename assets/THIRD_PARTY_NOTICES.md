# LibreToon — third-party notices

Documentation updated 2 November 2026. LibreToon's root LICENSE declares MIT for the project. That declaration does not replace the licenses of bundled third-party components, fonts or artwork.

This is a partial attribution record, not a compliance certificate.

## Rust dependencies

SVG import adds svgtypes 0.15.3 and kurbo 0.11.3. Both declare MIT OR Apache-2.0. Their registry archives were verified against Cargo.lock; their original packaged license texts are retained in [licenses/SVG-NOTICES.txt](licenses/SVG-NOTICES.txt) and their records in RUST-DEPENDENCIES.json. The historical inventory below predates these additions.

The ten direct dependencies in Cargo.toml declare MIT or MIT OR Apache-2.0 in their locally available manifests. Transitive dependencies include additional terms.

See [licenses/RUST-DEPENDENCIES.md](licenses/RUST-DEPENDENCIES.md) for package/version declarations and evidence status, and [licenses/RUST-NOTICES.txt](licenses/RUST-NOTICES.txt) for original license and notice texts from checksum-verified registry archives and pinned upstream revisions.

**All 452 external locked package archives have now been checked against Cargo.lock, including the previously pending 226.** Their license declarations are recorded. Ten of the eleven notice gaps have been closed using original release/source notices. dispatch is documented using its original MIT/author declaration and a labelled canonical MIT template; its original copyright notice remains unavailable. See the inventory. Manifest and checksum verification are not a complete compliance certificate. AND requirements, including font and Unicode terms, remain mandatory.

## Fonts

- Noto Sans CJK: SIL OFL 1.1; the inspected local face declares © 2014-2021 Adobe (http://www.adobe.com/). See [fonts/README.md](fonts/README.md), [font copyright evidence](fonts/COPYRIGHTS.md), and [OFL text](fonts/OFL-NotoSansCJK.txt).
- Fonts supplied with epaint_default_fonts 0.37.0: [notices and license texts](licenses/fonts/README.md), including Hack/Bitstream Vera, Ubuntu Font Licence, NotoEmoji OFL, and the MIT-licensed emoji/icon font and subset.
- The font metadata/candidate files were inspected, but the exact subset embedded in every platform/feature combination has not been established.
- User-selected artwork fonts are not bundled by this notice record and their individual terms have not been audited.

## Optional FFmpeg download

LibreToon installers and portable packages no longer contain an FFmpeg executable or
its corresponding-source bundle. Video/GIF export can use a user-selected executable
or, with explicit consent, download an immutable Imageio/PyPI wheel directly to that
user's application-data folder. No Python runtime or library is installed.
The archive size, HTTPS URL and SHA-256 are pinned in ffmpeg-downloads.json.

FFmpeg remains a separate process and retains its own license. Its reported license,
provider notices, version and exact download origin are kept beside the downloaded
executable. Imageio's notices refer to the upstream download, not LibreToon's MIT code.
The historical owned FFmpeg build/source/licensing evidence is retained under
assets/tools and scripts/ffmpeg in the source repository, excluded from packages.


## Project artwork

See [ASSET_PROVENANCE.md](ASSET_PROVENANCE.md) for the maintainer declaration of Codex-assisted visuals and the ChatGPT-generated blue-mouse/LT logo. [ARTWORK_PROVENANCE.md](ARTWORK_PROVENANCE.md) retains historical/hash evidence. Third-party fonts/glyphs/shaders remain separately attributed; this declaration is not an independent legal originality or rights certificate.

## Packaging status

CI packages only LibreToon/resources/notices and rejects accidental inclusion of ffmpeg,
ffprobe or an FFmpeg source ZIP. It does not compile, reproduce, download or redistribute
FFmpeg. Historical source/reproduction gates remain available for any future explicit
redistribution of those owned binaries; they are no longer a dependency of app packaging.
The optional client download is supplied directly by the named upstream provider and
is not a declaration that historical source-access limitations have been resolved.

## rstar security backport for 1.2.0

LibreToon uses rstar 0.12.2+libretoon.1, a local derivative of georust/rstar commit c8c5bf9e41468281d030869d409e3f67f1aaf5b7. Its src/ files are unchanged; the manifest updates heapless to 0.9.4. The upstream MIT license is reproduced below. Source and the alternative Apache-2.0 license are retained under vendor/rstar. Other dependency inventory entries above are historical; Cargo.lock is authoritative for current versions.

```text
Copyright (c) 2018 The rstar project developers

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```
