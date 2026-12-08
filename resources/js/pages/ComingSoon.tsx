interface Props {
    name: string;
    year: number;
}

export default function ComingSoon({ name, year }: Props) {
    return (
        <main className="flex min-h-screen flex-col items-center justify-center gap-4 bg-[#1b1b18] px-6 text-center text-white">
            <p className="font-serif text-5xl">{name}</p>
            <h1 className="text-sm font-medium tracking-[0.3em] text-white/70 uppercase">Prossimamente</h1>
            <p className="absolute inset-x-0 bottom-6 text-xs text-white/50">
                &copy; {year} {name}
            </p>
        </main>
    );
}
