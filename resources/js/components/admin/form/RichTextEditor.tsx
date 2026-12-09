// CKEditor 5 with the toolbar of the eraCms PHP Article page (admin/cms.js TinyMCE `toolbar`), loaded by RichTextField.
import { CKEditor } from '@ckeditor/ckeditor5-react';
import {
    AutoLink,
    Bold,
    ClassicEditor,
    Essentials,
    GeneralHtmlSupport,
    Heading,
    Indent,
    Italic,
    Link,
    List,
    Paragraph,
    SourceEditing,
    type EditorConfig,
} from 'ckeditor5';
import 'ckeditor5/ckeditor5.css';
import { useEffect, useMemo, useState } from 'react';
import { text, type FieldProps } from './types';

/** `undo redo | styleselect | bold italic | bullist numlist outdent indent | link | code`; PHP's `insertfile` and
 * `pagebreak` have no counterpart here: uploads come with Media, and the sanitizer drops a page break's markup. */
const TOOLBAR = [
    'undo',
    'redo',
    '|',
    'heading',
    '|',
    'bold',
    'italic',
    '|',
    'bulletedList',
    'numberedList',
    'outdent',
    'indent',
    '|',
    'link',
    '|',
    'sourceEditing',
];

const PLUGINS = [
    Essentials,
    Paragraph,
    Heading,
    Bold,
    Italic,
    List,
    Indent,
    Link,
    AutoLink,
    SourceEditing,
    GeneralHtmlSupport,
];

/** What the Article sanitizer (ammonia's default allowlist) keeps, so the editor keeps it too, such as the images and tables of
 * texts written with TinyMCE: the toolbar has no button for them, but editing around them no longer drops them. */
const SANITIZER_TAGS =
    /^(a|abbr|acronym|area|article|aside|b|bdi|bdo|blockquote|br|caption|center|cite|code|col|colgroup|data|dd|del|details|dfn|div|dl|dt|em|figcaption|figure|footer|h[1-6]|header|hgroup|hr|i|img|ins|kbd|li|map|mark|nav|ol|p|pre|q|rp|rt|rtc|ruby|s|samp|small|span|strike|strong|sub|summary|sup|table|tbody|td|th|thead|time|tr|tt|u|ul|var|wbr)$/;
const SANITIZER_ATTRIBUTES: Record<string, string[]> = {
    a: ['href', 'hreflang'],
    bdo: ['dir'],
    blockquote: ['cite'],
    col: ['align', 'char', 'charoff', 'span'],
    colgroup: ['align', 'char', 'charoff', 'span'],
    del: ['cite', 'datetime'],
    hr: ['align', 'size', 'width'],
    img: ['align', 'alt', 'height', 'src', 'width'],
    ins: ['cite', 'datetime'],
    ol: ['start'],
    q: ['cite'],
    table: ['align', 'char', 'charoff', 'summary'],
    tbody: ['align', 'char', 'charoff'],
    td: ['align', 'char', 'charoff', 'colspan', 'headers', 'rowspan'],
    th: ['align', 'char', 'charoff', 'colspan', 'headers', 'rowspan', 'scope'],
    thead: ['align', 'char', 'charoff'],
    tr: ['align', 'char', 'charoff'],
};
const HTML_SUPPORT = {
    allow: [
        { name: SANITIZER_TAGS, attributes: ['lang', 'title'] },
        ...Object.entries(SANITIZER_ATTRIBUTES).map(([name, attributes]) => ({ name, attributes })),
    ],
};

export default function RichTextEditor({
    id,
    labelId,
    label,
    value,
    onChange,
    required,
    invalid,
    errorId,
}: FieldProps) {
    const [editor, setEditor] = useState<ClassicEditor | null>(null);
    // The editor reads its configuration once, when it is created.
    const config = useMemo<EditorConfig>(
        () => ({
            licenseKey: 'GPL',
            plugins: PLUGINS,
            toolbar: { items: TOOLBAR, shouldNotGroupWhenFull: true },
            htmlSupport: HTML_SUPPORT,
            root: { label },
        }),
        [label],
    );

    // The editing area stands for the field: it carries the field id, so the page can focus it on an error.
    useEffect(() => {
        if (!editor) return;
        editor.editing.view.change((writer) => {
            const root = editor.editing.view.document.getRoot();
            if (!root) return;
            writer.setAttribute('id', id, root);
            writer.setAttribute('aria-required', String(required), root);
            writer.setAttribute('aria-invalid', String(invalid), root);
            if (errorId) writer.setAttribute('aria-describedby', errorId, root);
            else writer.removeAttribute('aria-describedby', root);
        });
    }, [editor, id, required, invalid, errorId]);

    // Source mode holds its edits in a textarea until the editor data is read: read it as the form is submitted, before the
    // page's own submit handler (React's, on the document root) posts the values.
    useEffect(() => {
        const form = editor?.ui.element?.closest('form');
        if (!editor || !form) return;
        const keepCurrent = () => onChange(editor.getData());
        form.addEventListener('submit', keepCurrent);
        return () => form.removeEventListener('submit', keepCurrent);
    }, [editor, onChange]);

    // As in PHP, the field label is not a `<label for>` target: a click on it focuses the editor.
    useEffect(() => {
        const caption = document.getElementById(labelId);
        if (!editor || !caption) return;
        const focus = () => editor.editing.view.focus();
        caption.addEventListener('click', focus);
        return () => caption.removeEventListener('click', focus);
    }, [editor, labelId]);

    return (
        <CKEditor
            editor={ClassicEditor}
            config={config}
            data={text(value)}
            onReady={setEditor}
            onAfterDestroy={() => setEditor(null)}
            onChange={(_event, changed) => onChange(changed.getData())}
        />
    );
}
