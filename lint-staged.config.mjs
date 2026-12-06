const FRONTEND_DIRECTORY = "crates/ui";
const GENERATED_BINDINGS_SUFFIX = "crates/ui/src/bindings.ts";

function quoteFilePaths(stagedFiles) {
  return stagedFiles.map((filePath) => `"${filePath}"`).join(" ");
}

function runInFrontend(command, stagedFiles) {
  return `pnpm --dir ${FRONTEND_DIRECTORY} exec ${command} ${quoteFilePaths(stagedFiles)}`;
}

export default {
  "crates/ui/src/**/*.{ts,tsx}": (stagedFiles) => {
    const handWrittenFiles = stagedFiles.filter(
      (filePath) => !filePath.endsWith(GENERATED_BINDINGS_SUFFIX),
    );
    if (handWrittenFiles.length === 0) {
      return [];
    }
    return [
      runInFrontend("oxlint --type-aware --fix", handWrittenFiles),
      runInFrontend("eslint --fix", handWrittenFiles),
      runInFrontend("oxfmt", handWrittenFiles),
      runInFrontend("node scripts/check-compiler.mjs", handWrittenFiles),
    ];
  },
  "*.rs": (stagedFiles) => [
    `rustfmt --edition 2024 ${quoteFilePaths(stagedFiles)}`,
    "cargo clippy --workspace --all-targets -- -D warnings",
  ],
  "{Cargo.toml,Cargo.lock,deny.toml,crates/**/Cargo.toml}": () => "cargo deny --locked check",
  "crates/ui/{package.json,pnpm-lock.yaml}": () => `pnpm --dir ${FRONTEND_DIRECTORY} run deps:check`,
};
