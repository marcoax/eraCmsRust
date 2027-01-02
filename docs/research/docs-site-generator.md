# Documentation site generator

Research for [#504](https://github.com/marcoax/eraCmsRust/issues/504), part of [#503](https://github.com/marcoax/eraCmsRust/issues/503). Checked on 2027-01-02.

## Recommendation

**VitePress, on the 2.0 alpha line, pinned to an exact version** (`2.0.0-alpha.21` today).

- It built the guides as they are once one small link rule was added (below). It renders GitHub alerts and the HTML tried, leaves folders out with `srcExclude`, and has `base`, local search and locales built in.
- It uses the toolchain the repository already has. `2.0.0-alpha.21` depends on Vite `^8.3.4` and also built with the repository's `vite` override (`npm:@voidzero-dev/vite-plus-core@8.3.8001`).
- The cost: it is an alpha, it does not check heading anchors, and it has no built-in versioning.

**Runner-up: Zensical** (`0.1.9`). It has the best built-in link and anchor validation of those built, but it is very young, has no versioning yet, and adds a Python toolchain.

### What would change the choice

- **Zensical ships versioning and a stable extension API**, and a Python step in the build is acceptable: choose Zensical.
- **Several versions must be a built-in feature at the first publication**: look at Docusaurus (versioning built in, but no official local search) or Rspress (versioning and search built in, but it did not build the current guides).
- **A pre-release dependency is not acceptable**: VitePress `1.6.4` is the stable line, but it is from August 2025, depends on Vite 5, and `npm audit` reported 3 vulnerabilities (1 critical, in `vite`) on a fresh install. Under the repository's `vite` override it printed Rolldown plugin errors. Zensical would then be the better choice.
- **VitePress 2 stays in alpha and breaks on an upgrade**: the sources are plain Markdown, so moving to another tool costs the configuration and the link rule, not the pages.

## Comparison

"Built" means the guides were built with that tool. Other cells come from documentation.

| | VitePress 2 alpha | Zensical | Starlight | Docusaurus | mdBook | Rspress 2 |
| --- | --- | --- | --- | --- | --- | --- |
| Version | [2.0.0-alpha.21, Oct 2026](https://github.com/vuejs/vitepress/releases) (stable: 1.6.4) | [0.1.9, Jan 2027](https://github.com/zensical/zensical/releases) | [0.43.4, Dec 2026](https://github.com/withastro/starlight/releases) | [3.10.2, Jul 2026](https://github.com/facebook/docusaurus/releases) | [0.5.4, Jul 2026](https://github.com/rust-lang/mdBook/releases) | [2.2.1, Dec 2026](https://github.com/web-infra-dev/rspress/releases) |
| License | [MIT](https://github.com/vuejs/vitepress/blob/main/LICENSE) | [MIT](https://github.com/zensical/zensical) | [MIT](https://github.com/withastro/starlight/blob/main/LICENSE) | [MIT](https://github.com/facebook/docusaurus/blob/main/LICENSE) | [MPL-2.0](https://github.com/rust-lang/mdBook/blob/master/LICENSE) | [MIT](https://github.com/web-infra-dev/rspress/blob/main/LICENSE) |
| Toolchain | Node, Vite | Python 3.11+ | Node, Astro | Node, React | Rust binary | Node, Rspack, React |
| `docs/` as the only source | Yes (built) | Yes (built) | No: [`src/content/docs` is fixed](https://github.com/withastro/starlight/blob/main/packages/starlight/src/loaders.ts) and [`title` frontmatter is required](https://starlight.astro.build/reference/frontmatter/#title-required) | Yes (docs only) | Yes, plus a `SUMMARY.md` | Failed on relative image paths |
| Leave folders out | [`srcExclude`](https://vitepress.dev/reference/site-config#srcexclude) | [`exclude_docs`](https://zensical.org/docs/setup/basics/) | Only what is in its folder | [`exclude`](https://docusaurus.io/docs/api/plugins/@docusaurus/plugin-content-docs) | Only `SUMMARY.md` pages are rendered; other files are copied | [`route.exclude`](https://v2.rspress.rs/api/config/config-basic) |
| Base path | [`base`](https://vitepress.dev/reference/site-config#base) | `site_url` | [`base`](https://docs.astro.build/en/reference/configuration-reference/#base) | [`baseUrl`](https://docusaurus.io/docs/api/docusaurus-config#baseUrl) | [`site-url`](https://rust-lang.github.io/mdBook/format/configuration/renderers.html) | `base` |
| Several versions | No ([open request](https://github.com/vuejs/vitepress/issues/109)) | No ([planned](https://github.com/zensical/backlog/issues/45)) | [Community plugin](https://github.com/HiDeoo/starlight-versions) | [Built in](https://docusaurus.io/docs/versioning) | No | [Built in](https://v2.rspress.rs/api/config/config-basic) |
| Several languages | [Built in](https://vitepress.dev/guide/i18n) | [One language per project](https://zensical.org/docs/setup/language/), linked by a language selector | [Built in](https://starlight.astro.build/guides/i18n/) | [Built in](https://docusaurus.io/docs/i18n/introduction) | No | Built in |
| Local search | [Built in](https://vitepress.dev/reference/default-theme-search) | [Built in](https://zensical.org/docs/setup/search/) | [Built in](https://starlight.astro.build/guides/site-search/) | [Community plugin or hosted service](https://docusaurus.io/docs/search) | [Built in](https://rust-lang.github.io/mdBook/format/configuration/renderers.html) | Built in |
| Broken files / anchors fail the build | [Files](https://vitepress.dev/reference/site-config#ignoredeadlinks) / no (built) | [Both](https://zensical.org/docs/setup/validation/), with `--strict` (built) | [Community plugin](https://github.com/HiDeoo/starlight-links-validator) | [Both](https://docusaurus.io/docs/api/docusaurus-config#onBrokenAnchors) | Neither (built) | [Both](https://v2.rspress.rs/api/config/config-build) (built) |
| GitHub alerts | [Yes](https://vitepress.dev/guide/markdown#github-flavored-alerts) (built) | [Opt-in](https://zensical.org/docs/authoring/admonitions/) (built) | [Community plugin](https://github.com/HiDeoo/starlight-github-alerts) | Not confirmed; [its own syntax is `:::`](https://docusaurus.io/docs/markdown-features/admonitions) | Yes (built) | [Yes](https://v2.rspress.rs/guide/use-mdx/container) |

Material for MkDocs is not a candidate: its repository says it [reaches end of life on 2027-05-05](https://github.com/squidfunk/mkdocs-material#readme) and names Zensical as the successor. MkDocs itself has had [no release since 1.6.1, August 2024](https://github.com/mkdocs/mkdocs/releases).

## What the builds showed

Input: `docs/` as on [#502](https://github.com/marcoax/eraCmsRust/pull/502) (commit `acbe6c3`), plus a probe page with a bad link, a bad anchor, alerts, `<picture>`, `<details>` and angle brackets.

**All tools.** The guides link to files that are not on the site (`../README.md`, `../CHANGELOG.md`, `../src/...`, `agents/...`). These work on GitHub and are dead on any site. Either a build rule rewrites them to GitHub URLs, or the Markdown writes them as absolute URLs.

**VitePress** (1.6.4 and 2.0.0-alpha.21):

- The first build failed on those outside links. A markdown-it rule of about 20 lines that rewrites them to GitHub, and maps `README.md` links to `index.md`, made the build pass. The README becomes the home page with [`rewrites`](https://vitepress.dev/guide/routing#route-rewrites).
- A missing page failed the build. A missing anchor did not.
- Its default heading slugs differ from GitHub's for some headings. A `slugify` function in [`markdown.anchor`](https://vitepress.dev/reference/site-config#markdown) made the probe heading match.
- **Linked images break silently.** The guides have 11 of the form `[![alt](images/x.webp)](images/x.webp)`. The image is bundled under a hashed name, but the link still points to `images/x.webp`, which is not in the output, and no error is raised. The implementation must copy `docs/images/` into the output (or rewrite those links) and check the built site.
- Markdown goes through the Vue compiler: a bare `<Model>` in prose [fails the build](https://vitepress.dev/guide/using-vue), and `{{ y }}` in prose renders empty. Inside backticks both are safe. The current guides built cleanly.
- A raw `<img src="images/...">` needed `./images/...`.

**Zensical** 0.1.9:

- It reported every outside link and bad anchor, with line and column, and `--strict` failed the build. Linked images were rewritten correctly.
- GitHub alerts showed as literal `[!CAUTION]` until `pymdownx.quotes` with `callouts` was enabled. GitHub-like slugs need `toc.slugify`.
- Markdown inside `<details>` stayed literal on the probe.
- No extension point for a link rewrite rule was found, so outside links would have to be absolute URLs in the Markdown. Its [Module API is still to come](https://zensical.org/roadmap/).

**mdBook** 0.5.4: alerts, HTML and anchors rendered well, but broken links passed without an error and `README.md` links became `README.html`, which does not exist (the README is written as `index.html`).

**Rspress** 2.2.1: link and anchor checks are good, but `images/x.webp` without `./` failed with "Module not found", even with link checking off. GitHub accepts that form.

## Notes for the implementation

- **Anchors:** run [lychee](https://github.com/lycheeverse/lychee) in CI. `lychee --offline --include-fragments` (0.25.0) on the source Markdown found exactly the probe's bad file and bad anchor, and nothing wrong in the guides. This checks what GitHub readers see, whatever the generator.
- **Toolchain:** the repository's `vite` override applies to a VitePress installed in the root `package.json`. The build above used that override with only VitePress installed, not the full root dependency tree.
- **Versions:** the site shows only the latest release for now. From 1.0, VitePress can publish one build per release tag under `/eraCmsRust/<version>/` with a version menu. This is our own CI work, not a feature of the tool.

## Not verified

- Starlight and Docusaurus were not built.
- Search quality and the look of the sites were not judged in a browser; checks were on build output.
- The GitHub Pages deployment itself was not tried.
- No date was found for a stable VitePress 2.0.
- Whether Zensical has an undocumented way to rewrite links.
