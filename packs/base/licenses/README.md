# The license ledger

Everything that ships with the game and is not code has an entry that says where it comes from and on what terms we may pass it on and sell it. A file without one stops the build. The credits and the store's disclosure of AI work are written from these entries. The rules are those of [content, section 5](../../../docs/tech/06-content-and-assets.md#5-planet-data-and-the-license-manifest).

## Where entries go

In a file named `licenses.toml` beside the files it covers, or in a folder above them. Each package writes the entries for its own files. This folder holds the entries that belong to no single file, such as the generation tools and voices we use.

These files need an entry:

- everything under `packs/` and `marketing/`, except `licenses.toml` and `README.md`
- under `crates/`, every file outside `tests/`, `benches/` and `examples/` that is not `.rs`, `.wgsl`, `.toml`, `.md` or `.py`

## An entry

```toml
[[asset]]
id       = "earth.height.glo30"          # unique in the whole game
files    = ["height/*.tile"]             # beside this file or below it. * stops at a slash, **/ is any folders or none. A pattern ends in a kind of file
source   = "https://registry.opendata.aws/copernicus-dem/"
license  = "Copernicus-DEM"
class    = "attribution"                 # public-domain, attribution, purchased or ours
origin   = "measured-data"               # measured-data, procedural-code, human-made, ai-written or generated
use      = "terrain"
evidence = "https://dataspace.copernicus.eu/..."  # where the terms can be read, or how we made it
notice   = "..."                         # the text the license wants shown, or "none" if it wants none
sha256   = "..."                         # needed unless there are no files, or all are ours and text
conditions = "..."                       # optional: on passing it on and on work made from it
made_with  = "voice.tool-name"           # needed for generated files: the id of the tool's own entry
```

For something we bought, `license` is `LicenseRef-Purchased-` and the seller's name, and `evidence` says where the contract and the receipt are kept. Our own files: `class = "ours"`, `notice = "none"`, `evidence` names the script or says who wrote it, and `license` is `CC-BY-SA-4.0`, or `GPL-3.0-or-later` for what is code.

`use` is one of `terrain`, `sky`, `ephemeris`, `table` (numbers a model reads), `content` (families, sites, Procedures), `texture`, `geometry`, `clutter`, `typeface`, `icon`, `text`, `citation` (the Almanac, the validation page and the credits), `sound-effect`, `music`, `voice`, `marketing` and `tool` (a generation model or a synthetic voice).

A generated file has the `license` and `class` that the tool's terms give us: those of our own files if they make its output ours, or else those in the tool's entry. The entry of a tool names no files, and its `origin` is `human-made`: it is somebody's product, and only what it makes is generated.

`cargo xtask licenses --fingerprints` prints the `sha256` of every entry. For several files it is that of a list with one line for each, sorted by path: its own SHA-256, two spaces, its path from the ledger's folder, and a line feed.

## What stops the build

- a file without an entry, a pattern that matches nothing, a file two entries claim, an entry without files whose `use` is not `tool`, or an `id` used twice
- a pattern that takes in every kind of file, such as `**`, `images/*` or `rock.*`
- an empty or missing `source`, `license`, `evidence`, `notice` or `origin`, words such as "TODO: ask", "unknown" or "n/a" in place of one, or anything that begins with "to do", "to be", "later", "fill in", "TBA", "WIP", "pending" or "not known" and so reads as still to be written, in any capitals, `notice = "none"` for the class `attribution`, or a word in `class`, `origin` or `use` that is not above
- somebody else's license that is non-commercial, share-alike, or not on the list in `xtask/src/licenses/terms.rs`. A new one is added there after the technical director has read its terms
- one of our files under any license but our two
- a `class` other than the one that list gives for the license, because the class decides what the credits must say
- a `territory` or a `revenue_cap`
- `origin = "generated"` with a `use` other than `clutter`, `sound-effect`, `voice` or `marketing`, or without a `made_with` that names a `tool` entry
- a file that no longer matches its `sha256`, or files without one that are somebody else's or not text. Text is what reads as UTF-8, so an SVG picture is text
- a Blender file anywhere in the repository
- a real agency, company or program named in anything the player can see, except in files whose `use` is `citation` ([game design, section 9.7](../../../docs/design/game-design-document.md#97-real-names)). The list is `xtask/src/licenses/names.rs`. Capitals make no difference, except for names of three letters, which count only in capitals in a text. The words of a name may be parted by spaces, hyphens, underscores, slashes or a new line. Names of files and of TOML keys count, in any capitals. In TOML, comments and what stands under the keys `source`, `evidence` and `reference` don't. Names that are also places or ordinary words, such as Apollo or Mercury, are on the list only in a form that can't be mistaken. Rust code and the ledger itself are not searched
