import { useEffect, useRef, useState, type InputHTMLAttributes, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import type { RelationOption } from './form/types';
import { leaveIfSessionEnded } from './leaveIfSessionEnded';

type Props = {
    attributes: InputHTMLAttributes<HTMLInputElement> & { id: string };
    labelId?: string;
    /** CSS classes added to the whole control. */
    className?: string;
    placeholder?: string;
    options?: RelationOption[];
    suggestUrl?: string;
    selected?: RelationOption;
    /** The options picked when several can be, drawn as tags: `onChange` then gives the one to add or remove. */
    chosen?: RelationOption[];
    onChange: (option?: RelationOption) => void;
};

function useSuggestions(url: string | undefined, term: string) {
    const [result, setResult] = useState<{ term: string; options: RelationOption[] | null }>();
    useEffect(() => {
        if (!url || !term) return;
        const controller = new AbortController();
        const timer = window.setTimeout(async () => {
            try {
                const response = await fetch(url + '?' + new URLSearchParams({ term }), {
                    signal: controller.signal,
                    headers: { Accept: 'application/json' },
                });
                if (leaveIfSessionEnded(response.status)) return;
                if (!response.ok) throw new Error(response.statusText);
                const items: { value: number; caption: string }[] = await response.json();
                setResult({ term, options: items.map(({ value, caption }) => ({ value, label: caption })) });
            } catch {
                if (!controller.signal.aborted) setResult({ term, options: null });
            }
        }, 200);
        return () => {
            window.clearTimeout(timer);
            controller.abort();
        };
    }, [url, term]);
    return result?.term === term ? result.options : undefined;
}

export default function SearchableSelect(props: Props) {
    const { t } = useTranslation('admin');
    const input = useRef<HTMLInputElement>(null);
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState<string | null>(null);
    const [active, setActive] = useState(-1);
    const options = props.options ?? [];
    const { chosen } = props;
    const picked = chosen ?? (props.selected ? [props.selected] : []);
    const term = query?.trim() ?? '';
    const suggestions = useSuggestions(props.suggestUrl, term);
    const matches = props.suggestUrl
        ? (suggestions ?? [])
        : term
          ? options.filter(({ label }) => label.toLowerCase().includes(term.toLowerCase()))
          : options;
    const showList = open && (!props.suggestUrl || !!term);
    const listId = `${props.attributes.id}-options`;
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

    function choose(option?: RelationOption) {
        props.onChange(option);
        if (chosen) setQuery(null);
        else close();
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
            if (matches[active]) choose(matches[active]);
        } else if (open && event.key === 'Escape') {
            event.preventDefault();
            close();
        } else if (event.key === 'Backspace' && chosen?.length && !query) {
            props.onChange(chosen[chosen.length - 1]);
        }
    }

    return (
        <div
            className={props.className ? `relative ${props.className}` : 'relative'}
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) close();
            }}
        >
            <div className="form-control flex flex-wrap items-center gap-1 py-1 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/25 has-[[aria-invalid=true]]:border-destructive">
                {chosen?.map((option) => (
                    <span
                        key={option.value}
                        className="inline-flex max-w-full items-center gap-1 rounded-sm bg-accent py-0.5 pr-1 pl-2 text-sm font-semibold text-accent-foreground"
                    >
                        <span className="truncate">{option.label}</span>
                        <button
                            type="button"
                            className="inline-flex size-5 shrink-0 items-center justify-center rounded-sm opacity-75 hover:opacity-100 max-lg:size-7"
                            aria-label={t('form.removeOption', { label: option.label })}
                            onClick={() => {
                                props.onChange(option);
                                input.current?.focus();
                            }}
                        >
                            <i className="fa-solid fa-times text-xs" aria-hidden="true" />
                        </button>
                    </span>
                ))}
                <input
                    {...props.attributes}
                    ref={input}
                    role="combobox"
                    autoComplete="off"
                    aria-autocomplete="list"
                    aria-expanded={showList}
                    aria-controls={showList ? listId : undefined}
                    aria-activedescendant={activeId}
                    className="min-w-16 flex-1 bg-transparent py-0.5 outline-none placeholder:text-muted-foreground"
                    placeholder={chosen?.length ? undefined : (props.placeholder ?? t('form.selectOption'))}
                    value={query ?? props.selected?.label ?? ''}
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
                {props.selected?.value != null && (
                    <button
                        type="button"
                        className="inline-flex size-6 shrink-0 items-center justify-center rounded-sm opacity-75 hover:opacity-100 max-lg:size-8"
                        aria-label={t('form.clear')}
                        onClick={() => choose()}
                    >
                        <i className="fa-solid fa-times text-xs" aria-hidden="true" />
                    </button>
                )}
                {!props.suggestUrl && (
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
                )}
            </div>
            {showList && (
                <div className="absolute top-full z-50 mt-1 w-full rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md">
                    <ul
                        id={listId}
                        role="listbox"
                        aria-labelledby={props.labelId}
                        aria-multiselectable={chosen ? true : undefined}
                        aria-label={props.placeholder}
                        className="max-h-72 overflow-y-auto"
                    >
                        {matches.map(({ value, label }, index) => (
                            <li
                                key={value}
                                id={`${listId}-${value}`}
                                role="option"
                                aria-selected={picked.some((option) => option.value === value)}
                                data-highlighted={index === active}
                                onMouseDown={(event) => event.preventDefault()}
                                onClick={() => choose(matches[index])}
                                className="flex cursor-pointer items-center gap-2 rounded-sm px-2 py-1.5 text-sm hover:bg-secondary aria-selected:bg-accent aria-selected:font-semibold data-[highlighted=true]:bg-secondary max-lg:py-2.5"
                            >
                                <span className="flex-1">{label}</span>
                                {chosen?.some((option) => option.value === value) && (
                                    <i className="fa-solid fa-check text-xs" aria-hidden="true" />
                                )}
                            </li>
                        ))}
                    </ul>
                    {matches.length === 0 && (
                        <p role="status" className="px-2 py-1.5 text-sm">
                            {props.suggestUrl && suggestions === undefined
                                ? t('list.loading')
                                : suggestions === null
                                  ? t('list.suggestError')
                                  : t('form.noResults')}
                        </p>
                    )}
                </div>
            )}
        </div>
    );
}
