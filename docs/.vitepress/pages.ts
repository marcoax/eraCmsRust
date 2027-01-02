// The one list of the site's pages: the home and the sidebar both read it. A page is listed once it exists,
// and a section appears with its first page.
export const sections = [
    {
        text: 'Start',
        blurb: 'Install eraCmsRust and sign in to the admin.',
        items: [
            { text: 'Installation', link: '/installation' },
            { text: 'Configuration', link: '/configuration' },
            { text: 'Troubleshooting', link: '/troubleshooting' },
        ],
    },
    {
        text: 'Develop the admin',
        blurb: 'Add sections, lists and forms for your own models.',
        items: [{ text: 'Fields', link: '/admin-fields' }],
    },
    {
        text: 'Develop',
        blurb: 'Run the project locally and add languages.',
        items: [
            { text: 'Local development', link: '/development' },
            { text: 'Languages and translations', link: '/languages' },
        ],
    },
    {
        text: 'Extend with AI',
        blurb: 'Describe a model and let an AI skill build its section.',
        items: [
            { text: 'Available skills', link: '/skills' },
            { text: 'Full example: Events', link: '/walkthroughs/add-an-admin-section' },
        ],
    },
    {
        text: 'Use the CMS',
        blurb: 'Manage pages, news, media and users.',
        items: [{ text: 'Product tour', link: '/product-tour' }],
    },
    {
        text: 'Run in production',
        blurb: 'Deploy and upgrade a site.',
        items: [
            { text: 'Deployment', link: '/deployment' },
            { text: 'Upgrades', link: '/upgrades' },
        ],
    },
];
