import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        // The documentation site has its own dependencies, which the application's checks do not install.
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**', 'docs/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        overrides: [
            {
                files: ['resources/js/pages/**', 'resources/js/components/**', 'resources/js/layouts/**'],
                plugins: ['react'],
                rules: {
                    'react/jsx-no-literals': [
                        'error',
                        {
                            noStrings: true,
                            ignoreProps: true,

                            restrictedAttributes: [
                                'alt',
                                'aria-description',
                                'aria-label',
                                'label',
                                'placeholder',
                                'title',
                            ],
                        },
                    ],
                },
            },
        ],
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'docs/architecture/**', 'resources/views/**', '.claude/settings.local.json'],
    },
    test: {
        include: ['resources/js/**/*.test.{ts,tsx}', 'scripts/**/*.test.mjs'],
    },
    // laravel-vite-plugin refuses to start a dev server in CI, and Vitest starts one.
    plugins: lazyPlugins(() =>
        process.env.VITEST
            ? []
            : [
                  laravel({
                      input: ['resources/js/app.tsx', 'resources/css/app.css', 'resources/css/admin/app.css'],
                      refresh: ['resources/views/**'],
                      // The Rust server uses HTTP by default.
                      detectTls: false,
                  }),
                  inertia(),
                  react(),
                  tailwindcss(),
              ],
    ),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
