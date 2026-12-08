interface Props {
    article: {
        title: string;
        subtitle?: string;
        description?: string;
    };
}

export default function Home({ article }: Props) {
    return (
        <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-6 px-6 py-24 text-[#1b1b18]">
            <header className="flex flex-col gap-2">
                {article.subtitle && (
                    <p className="text-sm font-medium tracking-wide text-[#706f6c] uppercase">{article.subtitle}</p>
                )}
                <h1 className="font-serif text-5xl">{article.title}</h1>
            </header>

            {article.description && (
                // Sanitized when the Article is saved, so it is printed as it is.
                <div className="article-body" dangerouslySetInnerHTML={{ __html: article.description }} />
            )}
        </main>
    );
}
