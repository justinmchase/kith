/**
 * `@justinmchase/kith` on JSR is a grammar package, not a JavaScript library.
 *
 * Install the Rust `kith` binary from GitHub Releases. Link `kith-runtime`
 * from crates.io. This package ships `uffda.jsonc`, `src/grammar/kith.lang.uff`,
 * and compiled `./bin` ModuleDeclarations so `jsr:@justinmchase/kith` grammar
 * imports resolve.
 */

/** Runtime that consumers should use. */
export const RUNTIME = "rust" as const;

/** One-line notice. */
export const NOTICE =
  "Kith's CLI and runtime are the Rust `kith` binary and the `kith-runtime` " +
  "crate. This JSR package exports the Kith grammar, not a JavaScript library.";

/** Linux install one-liner for the release CLI. */
export const CLI_INSTALL =
  "curl -fsSL https://github.com/justinmchase/kith/releases/latest/download/install.sh | bash";

/** Repository / docs URL. */
export const DOCS_URL = "https://github.com/justinmchase/kith";

/** Where compiled grammar artifacts live inside this package. */
export const GRAMMARS_NOTE =
  "Compiled ModuleDeclaration artifacts are under ./bin and the `.uff` source " +
  "is ./src/grammar/kith.lang.uff. Import the language as `jsr:@justinmchase/kith` " +
  "using this package's uffda.jsonc export.";
