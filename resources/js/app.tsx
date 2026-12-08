import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import WebsiteLayout from './layouts/WebsiteLayout';

void createInertiaApp({
    serverHead: true,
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
