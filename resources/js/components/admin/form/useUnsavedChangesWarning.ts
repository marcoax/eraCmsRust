// Port of eraCmsPhp admin/unsaved-changes.ts `protectEditForm`: an Admin User with unsaved edits is asked before leaving the
// page, through a link of the admin, any other Inertia visit, or closing and reloading the tab. The form's own save is not,
// nor is the reload of a page whose admin session has ended.
import { router } from '@inertiajs/react';
import { useEffect, useRef } from 'react';
import { adminSessionHasEnded } from '../leaveIfSessionEnded';
import type { AdminFormValues } from './AdminForm';

type Value = AdminFormValues[string] | undefined;

/** An empty value and a missing one post the same nothing, as `sameValues` in PHP. */
function sameValue(first: Value, second: Value): boolean {
    const nested = (value: Value) => (value !== null && typeof value === 'object' ? value : null);
    const [a, b] = [nested(first), nested(second)];
    if (a || b) return sameValues((a ?? {}) as AdminFormValues, (b ?? {}) as AdminFormValues);
    return (first ?? '') === (second ?? '');
}

export function sameValues(first: AdminFormValues, second: AdminFormValues): boolean {
    return [...new Set([...Object.keys(first), ...Object.keys(second)])].every((key) =>
        sameValue(first[key], second[key]),
    );
}

/**
 * Warns while `dirty`. Call the returned function as the form is saved: the save's own visit leaves without a question,
 * and a refused save, which keeps the input, keeps warning afterwards.
 */
export function useUnsavedChangesWarning(dirty: boolean, question: string): (saving: boolean) => void {
    const saving = useRef(false);
    useEffect(() => {
        if (!dirty) return;
        const warnBeforeUnload = (event: BeforeUnloadEvent) => {
            if (saving.current || adminSessionHasEnded()) return;
            event.preventDefault();
            // Older browsers show the prompt only with returnValue set.
            event.returnValue = '';
        };
        window.addEventListener('beforeunload', warnBeforeUnload);
        const stopVisits = router.on('before', (event) => {
            const { visit } = event.detail;
            if (visit.prefetch || saving.current) return;
            if (!window.confirm(question)) event.preventDefault();
        });
        return () => {
            window.removeEventListener('beforeunload', warnBeforeUnload);
            stopVisits();
        };
    }, [dirty, question]);

    return (value) => {
        saving.current = value;
    };
}
