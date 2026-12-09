import { createInertiaApp, router } from '@inertiajs/react';
import WebsiteLayout from './layouts/WebsiteLayout';

void createInertiaApp({
    serverHead: true,
    // Admin pages bring their own layout, so the admin code stays out of this entry.
    // Each side has its own stylesheet, chosen by the root view: see HandleInertiaRequests::root_view...
    layout: () => WebsiteLayout,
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
