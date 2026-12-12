// The open state and keyboard behaviour of the admin navbar's dropdown menus, as the dropdown-menu of eraCms PHP.
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';

export function useDropdownMenu() {
    const [open, setOpen] = useState(false);
    const root = useRef<HTMLDivElement>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const content = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) {
            return;
        }
        content.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();

        function closeOutside(event: PointerEvent) {
            if (!root.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        }
        document.addEventListener('pointerdown', closeOutside);

        return () => document.removeEventListener('pointerdown', closeOutside);
    }, [open]);

    function close() {
        setOpen(false);
        trigger.current?.focus();
    }

    function navigate(event: KeyboardEvent) {
        if (event.key === 'Escape') {
            close();
            return;
        }
        if (event.key === 'Tab') {
            setOpen(false);
            return;
        }
        const items = [...(content.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
        const current = items.indexOf(document.activeElement as HTMLElement);
        const next = {
            ArrowDown: (current + 1) % items.length,
            ArrowUp: (current - 1 + items.length) % items.length,
            Home: 0,
            End: items.length - 1,
        }[event.key];
        if (open && next !== undefined) {
            event.preventDefault();
            items[next]?.focus();
        }
    }

    return { open, setOpen, close, navigate, root, trigger, content };
}
