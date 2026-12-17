/**
 * Leaves for the admin login when a direct request's `status` says the admin session has ended. Returns whether it does.
 *
 * The page reloads and the server redirects it, so the configured Admin Path stays the server's matter.
 */
export function leaveIfSessionEnded(status: number): boolean {
    if (status !== 401) return false;
    // Unsaved edits cannot be saved any more: capturing runs before `useUnsavedChangesWarning` can ask about them.
    window.addEventListener('beforeunload', (event) => event.stopImmediatePropagation(), { capture: true, once: true });
    window.location.reload();
    return true;
}
