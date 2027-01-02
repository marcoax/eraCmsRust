import { sections, slug } from '../.vitepress/index-of-pages';
export default {
  paths: () => sections.flatMap((s) => s.pages).filter((p) => !p.file)
    .map((p) => ({ params: { page: slug(p.text), title: p.text } })),
};
