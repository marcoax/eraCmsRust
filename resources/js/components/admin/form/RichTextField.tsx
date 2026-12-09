// Port of eraCmsPhp WysiwygObject (`textarea.wysiwyg`, turned into an editor by admin/cms.js): the editor only exists in
// the browser, so the server render and the first paint draw a box of its size, then its own chunk loads.
import { lazy, Suspense, useSyncExternalStore } from 'react';
import type { FieldProps } from './types';

const RichTextEditor = lazy(() => import('./RichTextEditor'));

const noSubscription = () => () => {};

export default function RichTextField(props: FieldProps) {
    const inBrowser = useSyncExternalStore(
        noSubscription,
        () => true,
        () => false,
    );
    const loading = <div className="rich-text-loading" aria-busy="true" aria-labelledby={props.labelId} />;

    if (!inBrowser) return loading;

    return (
        <Suspense fallback={loading}>
            <RichTextEditor {...props} />
        </Suspense>
    );
}
