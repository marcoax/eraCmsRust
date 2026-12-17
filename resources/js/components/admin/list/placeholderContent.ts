import { leaveIfSessionEnded } from '../leaveIfSessionEnded';
import { xsrfToken } from '../xsrfToken';

export async function generateItems(url: string, size: string, total: number, progress: (done: number) => void) {
    for (let done = 0; done < total; done++) {
        const response = await fetch(url, {
            method: 'POST',
            headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
            body: new URLSearchParams({ size }),
            redirect: 'error',
        });
        if (leaveIfSessionEnded(response.status)) return 'failed';
        if (!response.ok) {
            const error = await response.json();
            return error.errors?.pool ? 'noPool' : 'failed';
        }
        progress(done + 1);
    }
    return null;
}
