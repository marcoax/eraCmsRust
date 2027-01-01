import type { MouseEvent } from 'react';

/** Whether a click on a link asks for this page: any other button or modifier opens its address elsewhere. */
export function isOrdinaryClick(event: MouseEvent): boolean {
    return event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;
}
