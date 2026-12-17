let sessionEnded = false;

/** Whether this page is leaving because the admin session has ended: its unsaved edits cannot be saved any more. */
export function adminSessionHasEnded(): boolean {
    return sessionEnded;
}

/**
 * Leaves for the admin login when a direct request's `status` says the admin session has ended. Returns whether it does.
 *
 * The page reloads and the server redirects it, so the configured Admin Path stays the server's matter.
 */
export function leaveIfSessionEnded(status: number): boolean {
    if (status !== 401) return false;
    // Set before the reload, so that `useUnsavedChangesWarning` does not ask.
    sessionEnded = true;
    window.location.reload();
    return true;
}
