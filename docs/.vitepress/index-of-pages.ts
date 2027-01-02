// PROTOTYPE. The page index decided in "Docs site: decide the page index". No file = a page still to write.
export type Page = { text: string; file?: string };
export type Section = { text: string; blurb: string; pages: Page[] };

export const sections: Section[] = [
  { text: 'Start', blurb: 'Install eraCmsRust and sign in to the admin.', pages: [
    { text: 'What eraCmsRust is' }, { text: 'Installation', file: 'installation' },
    { text: 'Configuration', file: 'configuration' }, { text: 'Troubleshooting' } ] },
  { text: 'Develop the admin', blurb: 'Add sections, lists and forms for your own models.', pages: [
    { text: 'How it works' }, { text: 'Your first section' }, { text: 'Configure a section' }, { text: 'Models' },
    { text: 'Lists' }, { text: 'Forms' }, { text: 'Fields', file: 'admin-fields' }, { text: 'Saving and validation' },
    { text: 'Translated texts' }, { text: 'Images and documents' }, { text: 'Roles and permissions' },
    { text: 'Menu and Dashboard' }, { text: 'Tests' } ] },
  { text: 'Develop', blurb: 'Run the project locally and add languages.', pages: [
    { text: 'Local development', file: 'development' }, { text: 'Core concepts' },
    { text: 'Languages and translations', file: 'languages' } ] },
  { text: 'Extend with AI', blurb: 'Describe a model and let an AI skill build its section.', pages: [
    { text: 'Available skills', file: 'skills' },
    { text: 'Full example: Events', file: 'walkthroughs/add-an-admin-section' } ] },
  { text: 'Use the CMS', blurb: 'Manage pages, news, media and users.', pages: [
    { text: 'Product tour', file: 'product-tour' } ] },
  { text: 'Run in production', blurb: 'Deploy, upgrade and back up a site.', pages: [
    { text: 'Deployment', file: 'deployment' }, { text: 'Upgrades' }, { text: 'Backup and restore' } ] },
  { text: 'Public website', blurb: 'What the public website already offers.', pages: [ { text: 'What it offers today' } ] },
];

export const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/-$/, '');
export const linkOf = (p: Page) => '/' + (p.file ?? `soon/${slug(p.text)}`);
