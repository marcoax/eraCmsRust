// PROTOTYPE, throwaway. Question: how should the home and one guide page of the docs site look?
import path from 'node:path';
import { defineConfig } from 'vitepress';
import { linkOf, sections } from './index-of-pages';

const repo = 'https://github.com/marcoax/eraCmsRust';
const src = path.resolve(import.meta.dirname, '..');
const excluded = /^(agents|adr|architecture|architecture-reviews)\//;

export default defineConfig({
  title: 'eraCmsRust',
  description: 'A multilingual CMS built with Rust.',
  base: '/eraCmsRust/',
  cleanUrls: true,
  srcExclude: ['README.md', 'agents/**', 'adr/**', 'architecture/**', 'architecture-reviews/**', 'walkthroughs/video/**'],
  rewrites: { 'home-prototype.md': 'index.md' },
  head: [['link', { rel: 'icon', href: '/eraCmsRust/favicon.ico' }]],
  markdown: {
    config(md) {
      md.core.ruler.push('outside-links', (state: any) => {
        const dir = path.dirname(path.join(src, state.env.relativePath ?? ''));
        for (const t of state.tokens) for (const c of t.children ?? []) {
          if (c.type !== 'link_open') continue;
          const href = c.attrGet('href');
          if (!href || /^([a-z]+:|#|\/)/i.test(href)) continue;
          const [file, hash] = href.split('#');
          const rel = path.relative(src, path.resolve(dir, file));
          const tail = hash ? `#${hash}` : '';
          if (rel === 'README.md') c.attrSet('href', '/');
          else if (/\.webp$/.test(rel)) c.attrSet('href', `${repo}/blob/main/docs/${rel}`);
          else if (rel.startsWith('..') || excluded.test(rel))
            c.attrSet('href', `${repo}/blob/main/${path.join('docs', rel)}${tail}`);
        }
      });
    },
  },
  themeConfig: {
    logo: { light: '/logo.svg', dark: '/logo-white.svg', alt: 'eraCmsRust' },
    siteTitle: false,
    search: { provider: 'local' },
    outline: [2, 3],
    nav: sections.map((s) => ({
      text: s.text, link: linkOf(s.pages.find((p) => p.file) ?? s.pages[0]),
      activeMatch: '^(' + s.pages.map((p) => linkOf(p)).join('|') + ')$',
    })),
    sidebar: sections.map((s) => ({ text: s.text, items: s.pages.map((p) => ({ text: p.text, link: linkOf(p) })) })),
    socialLinks: [{ icon: 'github', link: repo }],
    editLink: { pattern: `${repo}/edit/main/docs/:path`, text: 'Edit this page on GitHub' },
  },
});
