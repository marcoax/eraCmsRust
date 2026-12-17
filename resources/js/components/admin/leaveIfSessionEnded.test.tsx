// @vitest-environment jsdom
import { act, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';

type Upload = (...args: unknown[]) => unknown;
const pond = vi.hoisted(() => ({ process: undefined as Upload | undefined }));
vi.mock('react-filepond', () => ({
    registerPlugin: () => {},
    FilePond: ({ server }: { server: { process: Upload } }) => {
        pond.process = server.process;
        return null;
    },
}));

const i18n = createAdminI18n();
const reload = vi.fn();
let unmount = () => {};

beforeEach(() => {
    // Each test imports the modules afresh, as a page load does: the ended session is module state.
    vi.resetModules();
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.stubGlobal('location', { reload });
});

afterEach(() => {
    unmount();
    unmount = () => {};
    reload.mockClear();
    vi.useRealTimers();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

function render(node: ReactNode): HTMLElement {
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    act(() => root.render(<I18nextProvider i18n={i18n}>{node}</I18nextProvider>));
    unmount = () => {
        act(() => root.unmount());
        container.remove();
    };
    return container;
}

/** Whether the browser would ask before leaving the page. */
function asksBeforeLeaving(): boolean {
    return !window.dispatchEvent(new Event('beforeunload', { cancelable: true }));
}

/** Chrome calls the window's `beforeunload` listeners in registration order; jsdom would call capturing ones first. */
function callListenersInRegistrationOrder() {
    const addEventListener = window.addEventListener.bind(window);
    vi.spyOn(window, 'addEventListener').mockImplementation(
        (type: string, listener: EventListenerOrEventListenerObject) => addEventListener(type, listener),
    );
}

it('leaves without asking about the unsaved edits, on a 401 only', async () => {
    const { useUnsavedChangesWarning } = await import('./form/useUnsavedChangesWarning');
    const { leaveIfSessionEnded } = await import('./leaveIfSessionEnded');
    callListenersInRegistrationOrder();
    function DirtyForm() {
        useUnsavedChangesWarning(true, 'Leave?');
        return null;
    }
    render(<DirtyForm />);

    for (const status of [200, 403, 419, 422, 500]) expect(leaveIfSessionEnded(status)).toBe(false);
    expect(reload).not.toHaveBeenCalled();
    expect(asksBeforeLeaving()).toBe(true);

    expect(leaveIfSessionEnded(401)).toBe(true);
    expect(reload).toHaveBeenCalledTimes(1);
    expect(asksBeforeLeaving()).toBe(false);
});

it.each([
    { status: 401, reloads: 1, message: '' },
    { status: 403, reloads: 0, message: i18n.t('admin:media.error') },
])('an upload answered $status reloads $reloads times', async ({ status, reloads, message }) => {
    const { default: MediaUploadField } = await import('./form/MediaUploadField');
    const request = {
        open: vi.fn(),
        setRequestHeader: vi.fn(),
        send: vi.fn(),
        upload: {},
        status,
        responseText: '{}',
        onload: () => {},
    };
    vi.stubGlobal(
        'XMLHttpRequest',
        vi.fn(function () {
            return request;
        }),
    );
    const container = render(
        <MediaUploadField
            field={{
                key: 'image_media_id',
                kind: 'imageUpload',
                label: 'field.image',
                required: false,
                perLocale: false,
                width: null,
                modalWidth: null,
                rowItem: null,
                tab: 'content',
                uploadUrl: '/upload',
            }}
            name="image_media_id"
            id="field-image"
            labelId="label-image"
            label={i18n.t('admin:field.image')}
            value={null}
            onChange={vi.fn()}
            required={false}
            invalid={false}
        />,
    );

    act(() => {
        pond.process?.('file', new File(['x'], 'x.png'), {}, vi.fn(), vi.fn(), vi.fn(), vi.fn());
        request.onload();
    });

    expect(reload).toHaveBeenCalledTimes(reloads);
    expect(container.querySelector('#field-image-upload-error')?.textContent ?? '').toBe(message);
});

it.each([
    { status: 401, reloads: 1, message: i18n.t('admin:list.loading') },
    { status: 403, reloads: 0, message: i18n.t('admin:list.suggestError') },
])('suggestions answered $status reload $reloads times', async ({ status, reloads, message }) => {
    const { default: SearchableSelect } = await import('./SearchableSelect');
    vi.useFakeTimers();
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(Response.json({}, { status })));
    const container = render(
        <SearchableSelect attributes={{ id: 'article' }} suggestUrl="/suggest" onChange={vi.fn()} />,
    );
    const input = container.querySelector('input')!;

    await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, 'era');
        input.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => {
        await vi.advanceTimersByTimeAsync(200);
    });

    expect(reload).toHaveBeenCalledTimes(reloads);
    expect(container.querySelector('[role="status"]')?.textContent).toBe(message);
});
