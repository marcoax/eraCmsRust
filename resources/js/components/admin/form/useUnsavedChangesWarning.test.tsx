// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vite-plus/test';
import { useUnsavedChangesWarning } from './useUnsavedChangesWarning';

type Before = (event: { detail: { visit: { prefetch: boolean; only: string[] } }; preventDefault: () => void }) => void;
const inertia = vi.hoisted(() => ({ before: null as unknown }));

vi.mock('@inertiajs/react', () => ({
    router: {
        on: (_: string, listener: unknown) => {
            inertia.before = listener;
            return () => {};
        },
    },
}));

function Page() {
    useUnsavedChangesWarning(true, 'Leave?');
    return null;
}

it('asks before a visit that leaves the page, not before a reload of some of its props', () => {
    const ask = vi.spyOn(window, 'confirm').mockReturnValue(false);
    flushSync(() => createRoot(document.createElement('div')).render(<Page />));
    const preventDefault = vi.fn<() => void>();
    const visit = (only: string[]) =>
        (inertia.before as Before)({ detail: { visit: { prefetch: false, only } }, preventDefault });

    visit(['adminUser']);
    expect(ask).not.toHaveBeenCalled();
    expect(preventDefault).not.toHaveBeenCalled();

    visit([]);
    expect(ask).toHaveBeenCalledExactlyOnceWith('Leave?');
    expect(preventDefault).toHaveBeenCalledOnce();
});
