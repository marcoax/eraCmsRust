import { useRef } from 'react';
import { notifyAdmin } from '../AdminNotifier';
import { loadModalForm, type ModalFormData } from './ModalForm';

/** Reads one form at a time: `null` while another is on its way, or after telling the Admin User `failure`. */
export function useModalFormLoader(failure: string): (url: string) => Promise<ModalFormData | null> {
    const loading = useRef(false);

    return async (url) => {
        if (loading.current) return null;
        loading.current = true;
        const form = await loadModalForm(url);
        loading.current = false;
        if (!form) notifyAdmin(failure, 'error');
        return form;
    };
}
