import { createInertiaApp, router } from '@inertiajs/react';
import AdminLayout from './layouts/AdminLayout';
import WebsiteLayout from './layouts/WebsiteLayout';

void createInertiaApp({
    serverHead: true,
    // Each side has its own stylesheet, chosen by the root view: see HandleInertiaRequests::root_view...
    layout: (name) => (name.startsWith('Admin/') ? AdminLayout : WebsiteLayout),
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
