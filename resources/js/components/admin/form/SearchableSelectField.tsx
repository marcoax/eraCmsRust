import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { controlAttributes, type FieldProps } from './types';

export default function SearchableSelectField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const input = useRef<HTMLInputElement>(null);
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState<string | null>(null);
    const [active, setActive] = useState(-1);
    const options = props.field.options ?? [];
    const caption = options.find(({ value }) => value === props.value)?.label ?? '';
    const term = query?.trim().toLowerCase();
    const matches = term ? options.filter(({ label }) => label.toLowerCase().includes(term)) : options;
    const listId = `${props.id}-options`;
    const activeId = open && matches[active] ? `${listId}-${matches[active].value}` : undefined;

    useEffect(() => {
        if (activeId) document.getElementById(activeId)?.scrollIntoView({ block: 'nearest' });
    }, [activeId]);

    function close() {
        setOpen(false);
        setQuery(null);
        setActive(-1);
    }

    function show() {
        setOpen(true);
        input.current?.select();
    }

    function choose(value: number | null) {
        props.onChange(value);
        close();
        input.current?.focus();
    }

    function navigate(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            if (!open) show();
            if (!matches.length) return;
            const last = matches.length - 1;
            setActive(
                event.key === 'ArrowDown' ? Math.min(active + 1, last) : active < 0 ? last : Math.max(active - 1, 0),
            );
        } else if (open && event.key === 'Enter') {
            event.preventDefault();
            if (matches[active]) choose(matches[active].value);
        } else if (open && event.key === 'Escape') {
            event.preventDefault();
            close();
        }
    }

    return (
        <div
            className="relative"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) close();
            }}
        >
            <div className="form-control flex items-center gap-1 py-1 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/25 has-[[aria-invalid=true]]:border-destructive">
                <input
                    {...controlAttributes(props)}
                    ref={input}
                    role="combobox"
                    autoComplete="off"
                    aria-autocomplete="list"
                    aria-expanded={open}
                    aria-controls={open ? listId : undefined}
                    aria-activedescendant={activeId}
                    className="min-w-16 flex-1 bg-transparent py-0.5 outline-none placeholder:text-muted-foreground"
                    placeholder={t('form.selectOption')}
                    value={query ?? caption}
                    onFocus={(event) => event.target.select()}
                    onClick={() => {
                        if (!open) show();
                    }}
                    onKeyDown={navigate}
                    onChange={(event) => {
                        setOpen(true);
                        setQuery(event.target.value);
                        setActive(0);
                    }}
                />
                {props.value !== null && (
                    <button
                        type="button"
                        className="inline-flex size-6 shrink-0 items-center justify-center rounded-sm opacity-75 hover:opacity-100 max-lg:size-8"
                        aria-label={t('form.clear')}
                        onClick={() => choose(null)}
                    >
                        <i className="fa-solid fa-times text-xs" aria-hidden="true" />
                    </button>
                )}
                <button
                    type="button"
                    tabIndex={-1}
                    aria-label={t('form.selectOption')}
                    className="inline-flex size-6 shrink-0 items-center justify-center text-muted-foreground max-lg:size-8"
                    onClick={() => {
                        input.current?.focus();
                        if (open) close();
                        else show();
                    }}
                >
                    <i className="fa-solid fa-chevron-down text-xs" aria-hidden="true" />
                </button>
            </div>
            {open && (
                <div className="absolute top-full z-50 mt-1 w-full rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md">
                    <ul id={listId} role="listbox" aria-labelledby={props.labelId} className="max-h-72 overflow-y-auto">
                        {matches.map(({ value, label }, index) => (
                            <li
                                key={value}
                                id={`${listId}-${value}`}
                                role="option"
                                aria-selected={value === props.value}
                                data-highlighted={index === active}
                                onMouseDown={(event) => event.preventDefault()}
                                onClick={() => choose(value)}
                                className="cursor-pointer rounded-sm px-2 py-1.5 text-sm hover:bg-secondary aria-selected:bg-accent aria-selected:font-semibold data-[highlighted=true]:bg-secondary max-lg:py-2.5"
                            >
                                {label}
                            </li>
                        ))}
                    </ul>
                    {matches.length === 0 && (
                        <p role="status" className="px-2 py-1.5 text-sm">
                            {t('form.noResults')}
                        </p>
                    )}
                </div>
            )}
        </div>
    );
}
