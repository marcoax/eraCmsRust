import { cpSync, existsSync, statSync } from 'node:fs';
import path from 'node:path';
import { slug } from 'github-slugger';
import { defineConfig, type MarkdownRenderer } from 'vitepress';
import { sections } from './pages.ts';

const repository = 'https://github.com/marcoax/eraCmsRust';
// The branch the published site is built from, so a linked file matches the release the site describes.
const branch = 'docs-live';
const base = process.env.DOCS_BASE ?? '/eraCmsRust/';
const docs = path.resolve(import.meta.dirname, '..');
const unpublished = ['agents', 'adr', 'architecture', 'architecture-reviews', 'walkthroughs/video'];

// A link to a file that is not a page of the site opens that file on GitHub.
function linkOutsideFilesToGitHub(md: MarkdownRenderer) {
    md.core.ruler.push('outside-links', (state) => {
        const page: string = state.env.relativePath ?? '';
        for (const token of state.tokens.flatMap((block) => block.children ?? [])) {
            const href = token.type === 'link_open' ? token.attrGet('href') : null;
            if (!href || /^([a-z]+:|#|\/)/i.test(href)) continue;

            const [link, anchor] = href.split('#');
            const target = path.resolve(docs, path.dirname(page), link);
            const inDocs = path.relative(docs, target).split(path.sep).join('/');
            const outside =
                inDocs.startsWith('../') ||
                inDocs === 'README.md' ||
                unpublished.some((folder) => inDocs === folder || inDocs.startsWith(`${folder}/`));
            if (!outside) continue;
            if (!existsSync(target)) throw new Error(`${page} links to a missing file: ${href}`);

            const kind = statSync(target).isDirectory() ? 'tree' : 'blob';
            const file = path.posix.join('docs', inDocs);
            token.attrSet('href', `${repository}/${kind}/${branch}/${file}${anchor ? `#${anchor}` : ''}`);
        }
    });
}

export default defineConfig({
    title: 'eraCmsRust',
    description: 'A multilingual CMS built with Rust.',
    base,
    srcExclude: ['README.md', ...unpublished.map((folder) => `${folder}/**`)],
    head: [['link', { rel: 'icon', href: `${base}favicon.ico` }]],
    markdown: {
        // GitHub's anchors, so a link to a heading works in both places.
        anchor: { slugify: (title) => slug(title) },
        config: linkOutsideFilesToGitHub,
    },
    // An image that links to itself opens the full-size file, which the build would otherwise leave out.
    buildEnd: ({ outDir }) => cpSync(path.join(docs, 'images'), path.join(outDir, 'images'), { recursive: true }),
    themeConfig: {
        logo: { light: '/logo.svg', dark: '/logo-white.svg', alt: 'eraCmsRust' },
        siteTitle: false,
        search: { provider: 'local' },
        sidebar: sections.map(({ text, items }) => ({ text, items })),
        socialLinks: [{ icon: 'github', link: repository }],
    },
});
